cd ${VW_DST:-/var/tmp/vw}
rm -f /var/tmp/vw-int.db*
export VAAKYA_ROOT=/workspace/projects/1f589162-2f54-42c3-aeb4-d10fbfbfca99/work/Vaakya
export DATABASE_URL=file:/var/tmp/vw-int.db PAYLOAD_SECRET=it-secret-0123456789 NODE_OPTIONS="--no-deprecation"
npx vitest run --config ./vitest.config.mts "$@" 2>&1
echo EXIT=$?
