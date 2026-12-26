#!/usr/bin/env bash
# Leaves the shared PostgreSQL of tests and demos running, and returns when it accepts connections.
#
# The only place that knows its image, name and port: ci/stack.sh, the acceptance suite's global setup and
# ci/manual-server.sh call it. It is safe to call from several processes at once (a lock), and nobody
# stops the container at the end: every test and demo creates and drops a database of its own.
# Test data only, so fsync is off.
set -euo pipefail

NAME=akashic-salud-postgres
IMAGE=public.ecr.aws/docker/library/postgres:19-alpine
PORT=55433

exec 9> "${TMPDIR:-/tmp}/$NAME.$(id -u).lock"
flock 9

running=$(docker inspect --format '{{.State.Running}}' "$NAME" 2> /dev/null || echo missing)
case "$running" in
  true) ;;
  false) docker start "$NAME" > /dev/null ;;
  *)
    docker run -d --name "$NAME" -p "127.0.0.1:$PORT:5432" \
      -e POSTGRES_USER=salud -e POSTGRES_PASSWORD=salud \
      "$IMAGE" -c max_connections=200 -c fsync=off > /dev/null
    ;;
esac

# Over TCP: while the image creates its cluster, only its Unix socket answers.
for ((i = 0; i < 120; i++)); do
  docker exec "$NAME" pg_isready -q -h 127.0.0.1 -U salud && exit 0
  sleep 0.5
done
echo "$NAME no respondió en 60 s. Sus últimas líneas:" >&2
docker logs --tail 20 "$NAME" >&2
exit 1
