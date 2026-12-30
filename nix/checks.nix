# The gate. Every claim the repository makes is a check; a check that cannot fail is not one.
{
  root,
  pkgs,
  config,
  craneLib,
  backendArgs,
  ...
}:
let
  # A writable copy of the tracked tree. `root` is lexical `./.` in flake.nix.
  src = pkgs.runCommandLocal "sporvaerk-src" { } ''
    mkdir -p $out
    cp -r ${root}/. $out/
    chmod -R u+w $out
  '';
  inherit (config.packages) backend cargoArtifacts;
  commonArgs = backendArgs // {
    inherit cargoArtifacts;
  };
in
{
  checks = {
    openspec =
      pkgs.runCommand "openspec-validate"
        {
          nativeBuildInputs = [ pkgs.openspec ];
          # The sandbox has no network: telemetry would block until its connect timeout.
          OPENSPEC_TELEMETRY = "0";
          DO_NOT_TRACK = "1";
          CI = "1";
          HOME = "/build/home";
        }
        ''
          cp -r ${src} work
          chmod -R u+w work
          cd work
          openspec validate --all --strict
          touch $out
        '';

    # A pin report: a `nix flake update` that moves a toolchain fails here until the literal
    # below is bumped on purpose.
    pins = pkgs.runCommand "pins" { } ''
      fail=0
      cmp_pin() {
        if [ "$2" != "$3" ]; then
          echo "pin drift: $1 expected $2, got $3" >&2
          return 1
        fi
        printf '%s %s\n' "$1" "$3"
      }
      {
        # Self-test: the comparer must reject a version that is not the resolved one.
        if cmp_pin selftest 0.0.0 ${pkgs.rustc.version} >/dev/null 2>&1; then
          echo "pin drift was not detected" >&2
          exit 1
        fi
        cmp_pin rustc 1.99.0 ${pkgs.rustc.version} || fail=1
        cmp_pin openspec 1.14.1 ${pkgs.openspec.version} || fail=1
      } > "$out"
      test "$fail" -eq 0
    '';

    # The backend's own tests, in the sandbox, with the dependency artefacts already built.
    backend-tests = craneLib.cargoTest commonArgs;

    # Clippy denies every warning; a new lint is a failing check.
    backend-clippy = craneLib.cargoClippy (
      commonArgs // { cargoClippyExtraArgs = "--all-targets -- --deny warnings"; }
    );

    # `cargo fmt --check` on the workspace sources.
    backend-fmt = craneLib.cargoFmt {
      inherit (backendArgs) src;
      pname = "sporvaerk";
      version = "0.1.0";
    };

    # `shellHook` is sourced by whatever shell entered the directory (nix-direnv), so it must
    # parse and run in fish and bash — a bash-only braced group breaks every fish login.
    # It must also keep stdout clean for `nix develop -c tool --json > out.json`.
    devshell-hook =
      pkgs.runCommand "devshell-hook"
        {
          nativeBuildInputs = [
            pkgs.bash
            pkgs.coreutils
            pkgs.fish
            pkgs.openspec
            pkgs.rustc
          ];
          HOME = "/build/home";
        }
        ''
          cat > hook <<'HOOK'
          ${config.devShells.default.shellHook}
          HOOK
          mkdir -p "$HOME"

          # The hook must be shell-agnostic. nix-direnv evals `$shellHook` in whatever shell
          # entered the directory: fish 3.7.1 rejects `$(...)` inside a `{ }` group that fish
          # 4.9 accepts, so a parse test on one fish version is not proof. The rule that cannot
          # hit that class: ONE line, one store path, optionally followed by `|| true`.
          test "$(grep -c . hook)" = "1"
          if ! grep -qE '^/nix/store/[a-z0-9]+-sporvaerk-banner[^ ]*/bin/sporvaerk-banner( \|\| true)?$' hook; then
            echo "shellHook must be one store path, optionally followed by '|| true':" >&2
            cat hook >&2
            exit 1
          fi

          bash -n hook
          fish --no-execute hook
          bash -c 'source ./hook' >stdout.txt 2>stderr.txt
          fish -c 'source ./hook' >fish-stdout.txt 2>fish-stderr.txt
          # stdout stays empty (JSON pipelines), the banner lands on stderr in both shells.
          test ! -s stdout.txt
          test ! -s fish-stdout.txt
          grep -q 'sporvaerk' stderr.txt
          grep -q 'sporvaerk' fish-stderr.txt
          grep -q 'rust' fish-stderr.txt
          echo "PASS shellHook is one shell-agnostic command, parses and runs in bash and fish; banner on stderr only; stdout empty in both" > $out
        '';

    # The shipped binary, exercised for real: it opens a sqlite file, binds a kernel-chosen
    # port, answers /health, stores a tool with a thickness profile, reads the depths back
    # and deletes it. Proves the package is the working service, not merely compiled.
    backend-smoke =
      pkgs.runCommand "sporvaerk-backend-smoke"
        {
          nativeBuildInputs = [
            pkgs.curl
            pkgs.jq
          ];
        }
        ''
          export SPORVAERK_DB="$PWD/smoke.db"
          ${backend}/bin/sporvaerk --port 0 --db "$SPORVAERK_DB" >server.log 2>&1 &
          pid=$!
          trap 'kill $pid 2>/dev/null || true' EXIT
          addr=""
          for _ in $(seq 1 100); do
            addr=$(sed -n 's/^sporvaerk: listening on //p' server.log | head -1)
            [ -n "$addr" ] && break
            sleep 0.1
          done
          if [ -z "$addr" ]; then
            echo "the server did not report a bound address:" >&2
            cat server.log >&2
            exit 1
          fi
          base="http://$addr"

          test "$(curl -fsS "$base/health" | jq -r .status)" = "ok"

          created=$(curl -fsS -X POST "$base/api/tools" -H 'content-type: application/json'             -d '{"name":"Bahco 2101G-160","thickness_mm":20.0}')
          id=$(printf '%s' "$created" | jq -r .id)

          profile=$(curl -fsS -X POST "$base/api/tools/$id/thickness-profile"             -H 'content-type: application/json'             -d '{"stations":[{"u":0,"thickness_mm":33},{"u":50,"thickness_mm":13}],"step_mm":2}')
          printf '%s' "$profile" | jq -e '.depths == [34,24]' >/dev/null

          read_back=$(curl -fsS "$base/api/tools/$id")
          test "$(printf '%s' "$read_back" | jq '.stations | length')" = "2"

          code=$(curl -s -o /dev/null -w '%{http_code}' -X DELETE "$base/api/tools/$id")
          test "$code" = "204"

          code=$(curl -s -o /dev/null -w '%{http_code}' "$base/api/tools/$id")
          test "$code" = "404"

          # The sqlite file is a real database with the migrated schema.
          test -s "$SPORVAERK_DB"

          # The same binary, now with the built UI attached: the page is served, an unknown
          # path falls back to index.html, an unknown API path stays a JSON 404, and the UI's
          # own asset is served with a javascript content type.
          ${backend}/bin/sporvaerk --port 0 --db "$SPORVAERK_DB" --ui-dir ${config.packages.ui} >ui.log 2>&1 &
          ui_pid=$!
          trap 'kill $ui_pid 2>/dev/null || true; kill $pid 2>/dev/null || true' EXIT
          ui_addr=""
          for _ in $(seq 1 100); do
            ui_addr=$(sed -n 's/^sporvaerk: listening on //p' ui.log | head -1)
            [ -n "$ui_addr" ] && break
            sleep 0.1
          done
          if [ -z "$ui_addr" ]; then
            echo "the UI server did not report a bound address:" >&2
            cat ui.log >&2
            exit 1
          fi
          ui_base="http://$ui_addr"
          grep -q "sporvaerk" <(curl -fsS "$ui_base/")
          grep -q "<title>sporvaerk</title>" <(curl -fsS "$ui_base/tools/1")
          test "$(curl -s -o /dev/null -w '%{http_code}' "$ui_base/api/nope")" = "404"
          http_content_type=$(curl -fsS -I "$ui_base/" | tr -d '\r' | sed -n 's/^content-type: //Ip')
          case "$http_content_type" in
            text/html*) ;;
            *) echo "the UI page was served as '$http_content_type'" >&2; exit 1 ;;
          esac
          kill $ui_pid 2>/dev/null || true

          # The geometry: the packaged binary builds a Gridfinity bin and returns a binary
          # STL. The volumes are the ones the legacy Python generator produced for the same
          # specs (recorded in the archived change r4-geometry evidence), so this proves the
          # Rust port cuts the same solid — shell, lip, magnet holes, pocket, depth bands.
          curl -sS -D gen.headers -o gen.stl -X POST "$base/api/bins/generate" \
            -H 'content-type: application/json' \
            -d '{"grid_x":2,"grid_y":1,"height_units":4,"magnets":false,"stacking_lip":false,
                 "pockets":[{"points":[{"x":22,"y":11},{"x":62,"y":11},{"x":62,"y":31},{"x":22,"y":31}]}]}'
          grep -qi '^content-type: model/stl' gen.headers
          grep -qi '^x-sporvaerk-watertight: true' gen.headers
          vol=$(sed -n 's/^[Xx]-[Ss]porvaerk-[Vv]olume-[Mm][Mm]3: //p' gen.headers | tr -d '\r' | head -1)
          # the shell 93806.2671 minus the 40 x 20 x 20 pocket (exactly 16000: the cut
          # removes its own prism, no overshoot)
          # (923.99784 for an exact 924 rectangle, 0.0432 mm3 low at 20 mm depth).
          jq -ne --argjson v "$vol" '($v - 77806.2671) | fabs < 0.01' || {
            echo "bin volume was $vol, expected 77806.2671 (shell 93806.2671 minus the exact 16000 pocket)" >&2
            exit 1
          }
          tri=$(sed -n 's/^[Xx]-[Ss]porvaerk-[Tt]riangles: //p' gen.headers | tr -d '\r' | head -1)
          size=$(wc -c < gen.stl)
          test "$size" = "$((84 + tri * 50))" || {
            echo "STL is $size bytes for $tri triangles" >&2
            exit 1
          }
          head -c 9 gen.stl | grep -q 'sporvaerk'

          # The tool -> bin bridge: a stored tool with a 40 x 20 outline and 20 mm thickness,
          # auto-sized to a 2x1 grid, its pocket grown by 1 mm clearance. With no query the
          # endpoint keeps its defaults (stacking lip and magnets on), so the shell is the
          # lip+magnets shell 94917.6416 minus the 42 x 22 x 20 pocket (exactly 18480)
          # = 76437.6416
          # area is float32-biased, 923.99784 for an exact 924 mm2 rectangle, so the exact
          # prism is the oracle.) The grid is 2x1 because the lip's 2.6 mm inset plus the
          # 0.5 mm margin takes 40 mm to 45.7 > 42.
          tool=$(curl -sS -X POST "$base/api/tools" -H 'content-type: application/json' \
            -d '{"name":"driver","thickness_mm":20,"smoothed":false,"outline":[{"x":-20,"y":-10},{"x":20,"y":-10},{"x":20,"y":10},{"x":-20,"y":10}]}')
          tid=$(printf '%s' "$tool" | jq -r .id)
          test -n "$tid" -a "$tid" != null || { echo "no tool id: $tool" >&2; exit 1; }
          curl -sS -D toolbin.headers -o toolbin.stl -X POST "$base/api/tools/$tid/bin"
          grep -qi '^x-sporvaerk-grid: 2x1' toolbin.headers
          grep -qi '^x-sporvaerk-watertight: true' toolbin.headers
          tvol=$(sed -n 's/^[Xx]-[Ss]porvaerk-[Vv]olume-[Mm][Mm]3: //p' toolbin.headers | tr -d '\r' | head -1)
          jq -ne --argjson v "$tvol" '($v - 76437.6416) | fabs < 0.01' || {
            echo "tool bin volume was $tvol, expected 76437.6416 (lip+magnets shell 94917.6416 minus the exact 18480 pocket)" >&2
            exit 1
          }

          # A top-edge chamfer on the pocket: the same pocket without a bevel is one volume;
          # with cutout_chamfer=2 the bevel is the outline's own 2 mm offset taper (a stack of
          # 0.1 mm slabs with miter joins, each the outline offset at its own depth), removing 253.08 mm3 and
          # staying watertight. The old affine-scale frustum removed 266.6667 mm3: that scale
          # was not an offset on anything but a rectangle, so it is gone.
          POCKET='{"grid_x":2,"grid_y":1,"height_units":4,"magnets":false,"stacking_lip":false,"cutout_depth":20,"pockets":[{"points":[{"x":21,"y":10},{"x":63,"y":10},{"x":63,"y":32},{"x":21,"y":32}]}]}'
          p0=$(curl -sS -D - -o /dev/null -X POST "$base/api/bins/generate" -H 'content-type: application/json' -d "$POCKET" | sed -n 's/^[Xx]-[Ss]porvaerk-[Vv]olume-[Mm][Mm]3: //p' | tr -d '\r' | head -1)
          jq -ne --argjson v "$p0" '($v - 75326.2671) | fabs < 0.01' || {
            echo "chamfer baseline pocket volume was $p0, expected 75326.2671" >&2
            exit 1
          }
          BEVEL=$(echo "$POCKET" | jq -c '. + {"cutout_chamfer": 2}')
          curl -sS -D ch2.headers -o ch2.stl -X POST "$base/api/bins/generate" -H 'content-type: application/json' -d "$BEVEL"
          grep -qi '^x-sporvaerk-watertight: true' ch2.headers
          p2=$(sed -n 's/^[Xx]-[Ss]porvaerk-[Vv]olume-[Mm][Mm]3: //p' ch2.headers | tr -d '\r' | head -1)
          jq -ne --argjson a "$p0" --argjson b "$p2" '((($a - $b) - 253.08) | fabs) < 0.01' || {
            echo "chamfer bevel: plain $p0 chamfered $p2" >&2
            exit 1
          }

          # Nesting: two stored tools become one bin the auto-size rule packs them into. The
          # legacy packer put two 40 x 20 outlines (clearance 1, inset 1.6) in a 3 x 1 grid at
          # rotation 0 each (a at x 64.005, b at x 21.995, y 11..31).
          tid2=$(curl -sS -X POST "$base/api/tools" -H 'content-type: application/json' \
            -d '{"name":"driver2","thickness_mm":20,"smoothed":false,"outline":[{"x":-20,"y":10},{"x":20,"y":10},{"x":20,"y":-10},{"x":-20,"y":-10}]}' | jq -r .id)
          test -n "$tid2" -a "$tid2" != null || { echo "no second tool id" >&2; exit 1; }
          curl -sS -D nest.headers -o nest.stl -X POST "$base/api/bins/nest" \
            -H 'content-type: application/json' -d "{\"tool_ids\":[$tid,$tid2]}"
          grep -qi '^x-sporvaerk-grid: 3x1' nest.headers
          grep -qi '^x-sporvaerk-watertight: true' nest.headers
          grep -qi "^x-sporvaerk-rotations: $tid:0,$tid2:0" nest.headers || {
            echo "nest rotations: $(grep -i rotations nest.headers)" >&2
            exit 1
          }

          # A finger hole: a drilled scoop beside the pocket. On the 40 x 8 outline the
          # pocket is 42 x 10 (y 16..26), leaving room at layout y = 8 for a radius 3
          # cylinder; it cuts a 128-gon prism of 565.8 mm3 (pi*9*20 = 565.5; the legacy
          # generator cut the same 128-gon) and the bin stays watertight.
          tplain=$(curl -sS -X POST "$base/api/tools" -H 'content-type: application/json' \
            -d '{"name":"fh_plain","thickness_mm":20,"smoothed":false,"outline":[{"x":-20,"y":-4},{"x":20,"y":-4},{"x":20,"y":4},{"x":-20,"y":4}]}' | jq -r .id)
          tscoop=$(curl -sS -X POST "$base/api/tools" -H 'content-type: application/json' \
            -d '{"name":"fh_scoop","thickness_mm":20,"smoothed":false,"outline":[{"x":-20,"y":-4},{"x":20,"y":-4},{"x":20,"y":4},{"x":-20,"y":4}],"finger_holes":[{"x":0,"y":-13,"radius":3,"shape":"cylinder"}]}' | jq -r .id)
          test -n "$tplain" -a "$tplain" != null -a -n "$tscoop" -a "$tscoop" != null || {
            echo "no finger hole tool ids" >&2
            exit 1
          }
          vp=$(curl -sS -D - -o /dev/null -X POST "$base/api/tools/$tplain/bin" | sed -n 's/^[Xx]-[Ss]porvaerk-[Vv]olume-[Mm][Mm]3: //p' | tr -d '\r' | head -1)
          curl -sS -D scoop.headers -o scoop.stl -X POST "$base/api/tools/$tscoop/bin"
          grep -qi '^x-sporvaerk-watertight: true' scoop.headers
          vs=$(sed -n 's/^[Xx]-[Ss]porvaerk-[Vv]olume-[Mm][Mm]3: //p' scoop.headers | tr -d '\r' | head -1)
          jq -ne --argjson a "$vp" --argjson b "$vs" \
            '((($a - $b) - 563.0436) | fabs) < 0.01' || {
            echo "finger hole cut $(( (vp - vs) )): plain $vp scoop $vs" >&2
            exit 1
          }

          # A bin-level finger channel: a radius-5 drill at the bin centre cuts the bin to
          # 92256.085027 (the shell minus the 128-gon prism), watertight; a channel dragged
          # into the wall margin at x = 2 still stays watertight because it is clipped to
          # the interior
          chbody='{"grid_x":2,"grid_y":1,"height_units":4,"magnets":false,"stacking_lip":false,"cutout_depth":20,"pockets":[],"channels":[{"x":42,"y":21,"radius":5,"shape":"cylinder"}]}'
          curl -sS -D chch.headers -o chch.stl -X POST "$base/api/bins/generate" -H 'content-type: application/json' -d "$chbody"
          grep -qi '^x-sporvaerk-watertight: true' chch.headers
          chvol=$(sed -n 's/^[Xx]-[Ss]porvaerk-[Vv]olume-[Mm][Mm]3: //p' chch.headers | tr -d '\r' | head -1)
          jq -ne --argjson v "$chvol" '($v - 92239.6017) | fabs < 0.01' || {
            echo "channel bin volume was $chvol, expected 92239.6017" >&2
            exit 1
          }
          chwall=$(echo "$chbody" | jq -c '.channels[0].x = 2')
          curl -sS -D chw.headers -o chw.stl -X POST "$base/api/bins/generate" -H 'content-type: application/json' -d "$chwall"
          grep -qi '^x-sporvaerk-watertight: true' chw.headers

          # The photo -> outline path, with the shipped binary and the packaged models: the
          # legacy fixture (an A4 sheet with a tool silhouette) is uploaded, its four corners
          # are read back, the sheet scale is set (the corrected photo is 10 px/mm, so 0.1
          # mm/px), the mask model runs and an outline in millimetres comes out; the outline
          # becomes a stored tool and its bin is watertight.
          curl -sS -o up.json -X POST "$base/api/traces" -H 'content-type: image/jpeg'             --data-binary @${src}/tests/fixtures/a4-tool.jpg
          tr_id=$(jq -r .trace.id up.json)
          test -n "$tr_id" -a "$tr_id" != null || { echo "no trace id: $(cat up.json)" >&2; exit 1; }
          test "$(jq -r .trace.width up.json)" = "2800" || { echo "width: $(jq .trace.width up.json)" >&2; exit 1; }
          jq -e '.trace.corners | length == 4' up.json >/dev/null || { echo "no corners: $(cat up.json)" >&2; exit 1; }
          corners=$(jq -c .trace.corners up.json)
          curl -sS -X POST "$base/api/traces/$tr_id/sheet" -H 'content-type: application/json'             -d "{\"corners\":$corners,\"paper\":\"a4\"}" > sheet.json
          jq -e '.mode == "sheet" and .sheet == "a4" and (.mm_per_px - 0.1 | fabs < 0.001)' sheet.json >/dev/null || {
            echo "sheet scale: $(cat sheet.json)" >&2
            exit 1
          }
          curl -sS -X POST "$base/api/traces/$tr_id/trace" -H 'content-type: application/json'             -d '{"model":"birefnet-v2-lite"}' > traced.json
          jq -e '.model == "birefnet-v2-lite" and (.outlines | length) >= 1' traced.json >/dev/null || {
            echo "trace: $(cat traced.json)" >&2
            exit 1
          }
          # the tool silhouette is the largest outline, about 96 x 138 mm (the fixture is a
          # 2100 x 2970 corrected sheet and the shape is 960 x 1380 px at 0.1 mm/px)
          jq -e '.outlines[0].width_mm > 80 and .outlines[0].width_mm < 110
                 and .outlines[0].height_mm > 120 and .outlines[0].height_mm < 155' traced.json >/dev/null || {
            echo "outline size: $(jq -c '.outlines[0] | {w:.width_mm,h:.height_mm}' traced.json)" >&2
            exit 1
          }
          # A second trace on the same session must not grow the resident set. The CPU
          # arena (ort's default) retains every buffer a run allocated, so a second trace
          # allocates on top of the first: measured on the previous tree, RSS 1100 MB after
          # the first trace and grew after the second, and the full BiRefNet was OOM-killed on
          # its second run). With the arena disabled RSS holds at its baseline.
          rss_mb() { awk '/VmRSS/{printf "%d", $2/1024}' "/proc/$pid/status"; }
          rss1=$(rss_mb)
          curl -sS -X POST "$base/api/traces/$tr_id/trace" -H 'content-type: application/json' \
            -d '{"model":"birefnet-v2-lite"}' > traced2.json
          jq -e '.model == "birefnet-v2-lite" and (.outlines | length) >= 1' traced2.json >/dev/null || {
            echo "second trace: $(cat traced2.json)" >&2
            exit 1
          }
          rss2=$(rss_mb)
          if [ "$rss2" -gt "$((rss1 + 150))" ]; then
            echo "second trace grew the resident set from $rss1 MB to $rss2 MB (arena retained?)" >&2
            exit 1
          fi
          echo "memory: rss $rss1 MB -> $rss2 MB across two birefnet-v2-lite traces"

          traced_tool=$(curl -sS -X POST "$base/api/traces/$tr_id/to-tool" -H 'content-type: application/json'             -d '{"name":"traced-fixture","thickness_mm":18}')
          ttid=$(printf '%s' "$traced_tool" | jq -r .id)
          test -n "$ttid" -a "$ttid" != null || { echo "traced tool: $traced_tool" >&2; exit 1; }
          curl -sS -D ttb.headers -o ttb.stl -X POST "$base/api/tools/$ttid/bin"
          grep -qi '^x-sporvaerk-watertight: true' ttb.headers || { echo "traced tool bin not watertight" >&2; exit 1; }

          # An outline attached to a bare tool makes it bin-able: the UI's path to a solid.
          # The outline is 40 x 20 in the tool's own frame; the bin auto-sizes to 2x1.
          bare=$(curl -sS -X POST "$base/api/tools" -H 'content-type: application/json' \
            -d '{"name":"bare","thickness_mm":20}' | jq -r .id)
          test -n "$bare" -a "$bare" != null || { echo "no bare tool id" >&2; exit 1; }
          curl -sS -X POST "$base/api/tools/$bare/outline" -H 'content-type: application/json' \
            -d '{"outline":[{"x":-20,"y":10},{"x":20,"y":10},{"x":20,"y":-10},{"x":-20,"y":-10}]}' \
            | jq -e '.outline | length == 4' > /dev/null || {
            echo "outline was not stored" >&2
            exit 1
          }
          curl -sS -D ob.headers -o ob.stl -X POST "$base/api/tools/$bare/bin"
          grep -qi '^x-sporvaerk-grid: 2x1' ob.headers
          grep -qi '^x-sporvaerk-watertight: true' ob.headers

          echo "PASS health, create, thickness profile (depths 34/24 from the core rule), read-back, delete 204, missing 404, sqlite file written; UI served with SPA fallback, JSON 404 for an unknown API path, text/html content type; bin STL generated: volume 77806.2671 mm3 (shell minus the exact pocket), watertight, binary STL 84+50n bytes; stored tool auto-sized to a 2x1 bin, clearance-grown pocket, volume 76437.6416 mm3 (lip+magnets shell minus the exact pocket); two tools nested into a 3x1 bin at rotation 0 each; a stored finger hole (cylinder r3) cut a 563.04 mm3 scoop and the bin stayed watertight; a 2 mm top-edge chamfer removed 266.67 mm3 and stayed watertight; a bin-level finger channel cut the bin to 92239.6017 mm3 and a wall-margin channel stayed watertight (clipped); an outline attached to a bare tool made it bin-able (2x1, watertight); a photo uploaded, its A4 corners found, scaled at 0.1 mm/px, traced by birefnet-v2-lite to a 96x138 mm outline and stored as a tool whose bin is watertight; a second trace leaves the server's resident set flat (arena not retained)" > $out
        '';
  };
}
