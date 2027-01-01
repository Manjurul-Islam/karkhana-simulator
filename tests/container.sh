#!/bin/sh
# Check a container image: sh tests/container.sh IMAGE
set -eu
id=$(docker run --rm -d -p 127.0.0.1:8986:8986 "$1")
trap 'docker rm -f "$id" >/dev/null 2>&1 || true' EXIT
curl -fsS --retry 10 --retry-delay 1 --retry-all-errors http://127.0.0.1:8986/api/state |
  python3 -c 'import json,sys; assert len(json.load(sys.stdin)["machines"]) == 6'
curl -fsS http://127.0.0.1:8986/ | grep -qi '<html'

# It must stop by itself, before Docker gives up after ten seconds and kills it.
start=$(date +%s)
docker stop "$id" >/dev/null
test $(($(date +%s) - start)) -lt 5

docker run --rm -v "$PWD/examples/scenarios:/work:ro" "$1" run /work/boiler-fault.json
echo "Passed: container starts, serves, stops and runs scenarios"
