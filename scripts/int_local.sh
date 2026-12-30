SELF_DIR=$(cd "$(dirname "$0")" && pwd)
cd ${VW_DST:-$SELF_DIR/../web}
rm -f /var/tmp/vw-int.db*
export VAAKYA_ROOT=${VAAKYA_ROOT:-$(cd "$(dirname "$0")/.." && pwd)}
export DATABASE_URL=file:/var/tmp/vw-int.db PAYLOAD_SECRET=it-secret-0123456789 NODE_OPTIONS="--no-deprecation"
npx vitest run --config ./vitest.config.mts "$@" 2>&1
echo EXIT=$?
