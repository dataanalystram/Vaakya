# sandbox helper: copy web/ to /tmp (installs on the network disk get OOM-killed), install, tsc, int tests [file]
SRC=$(cd "$(dirname "$0")/../.." && pwd); W=/tmp/all
mkdir -p $W/web && (cd $SRC && tar --exclude=node_modules --exclude=.next -cf - web) | tar -xf - -C $W
cd $W/web
export NEXT_TELEMETRY_DISABLED=1 NODE_OPTIONS="--no-deprecation --max-old-space-size=2560"
[ -d node_modules/.pnpm ] || { CI=true pnpm install --frozen-lockfile --store-dir /tmp/pstore > $W/install.log 2>&1; echo INSTALL=$?; }
pnpm exec tsc --noEmit -p . > $W/tsc.log 2>&1; echo TSC=$?; tail -15 $W/tsc.log
rm -f $W/app.db; export VAAKYA_ROOT=$SRC
DATABASE_URL=file:$W/app.db PAYLOAD_SECRET=it-secret-0123456789 timeout 900 pnpm exec vitest run --config ./vitest.config.mts ${1:-} > $W/int.log 2>&1; echo INT=$?
grep -E "✓|×|FAIL|Test Files|Tests " $W/int.log | tail -40
