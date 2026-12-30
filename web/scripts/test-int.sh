#!/bin/sh
# Recreate the Postgres test DB and run the Payload integration tests.
set -e
cd "$(dirname "$0")/.."
sudo -u postgres psql -q -c "DROP DATABASE IF EXISTS vaakya_test;" -c "CREATE DATABASE vaakya_test OWNER vaakya;" 2>/dev/null
export DATABASE_URL=postgres://vaakya:vaakya@127.0.0.1:5432/vaakya_test
export PAYLOAD_SECRET=it-secret-0123456789
exec npx vitest run --config ./vitest.config.mts "$@"
