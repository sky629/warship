#!/bin/sh
# 이 컴퓨터에서 서버와 웹 페이지를 열고, Cloudflare의 임시 터널 하나로 바깥에 내보냅니다.
# 실행: sh scripts/play-with-friends.sh
# 끝에 나오는 주소를 친구에게 보내면 됩니다. Ctrl-C를 누르면 서버, 페이지, 터널이 모두 꺼지고 주소는 더 이상 쓸 수 없습니다.
# 주소는 실행할 때마다 바뀝니다. 주소를 아는 사람은 누구나 들어올 수 있습니다.
# 필요한 것: cloudflared (`brew install cloudflared`), trunk, python3.
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
# 개발에 쓰는 포트(서버 7777, trunk serve 8080)와 겹치지 않는 포트입니다.
game_port=${GAME_PORT:-7788}
page_port=${PAGE_PORT:-8788}
# 터널이 연결하는 포트입니다. 중계기가 페이지와 게임 서버로 나누어 넘깁니다.
front_port=${FRONT_PORT:-8789}
dist="$root/target/friends/dist"
logs="$root/target/friends/logs"
mkdir -p "$logs"

for tool in cloudflared trunk python3; do
    command -v "$tool" > /dev/null || { echo "$tool 이(가) 없습니다" >&2; exit 1; }
done

echo "웹 페이지와 서버를 빌드합니다 (처음에는 몇 분이 걸립니다)"
(cd "$root/crates/client" && trunk build --release --cargo-profile wasm-release --dist "$dist")
(cd "$root" && cargo build --release --locked -p warship_dedicated)

pids=""
stop() {
    # shellcheck disable=SC2086
    [ -n "$pids" ] && kill $pids 2> /dev/null
    exit 0
}
trap stop INT TERM EXIT

"$root/target/release/warship-dedicated" --addr "127.0.0.1:$game_port" > "$logs/server.log" 2>&1 &
pids="$pids $!"
python3 -m http.server "$page_port" --bind 127.0.0.1 --directory "$dist" > "$logs/page.log" 2>&1 &
pids="$pids $!"
python3 "$root/scripts/friends_proxy.py" "$front_port" "$page_port" "$game_port" > "$logs/proxy.log" 2>&1 &
pids="$pids $!"
cloudflared tunnel --no-autoupdate --url "http://127.0.0.1:$front_port" > "$logs/tunnel.log" 2>&1 &
pids="$pids $!"

# 터널이 정해 준 주소가 기록에 나올 때까지 기다립니다.
address() {
    tries=0
    while [ "$tries" -lt 60 ]; do
        found=$(grep -o 'https://[a-z0-9-]*\.trycloudflare\.com' "$1" | head -1 || true)
        [ -n "$found" ] && { echo "$found"; return 0; }
        tries=$((tries + 1))
        sleep 1
    done
    echo "터널의 주소를 받지 못했습니다: $1" >&2
    return 1
}
page=$(address "$logs/tunnel.log")

echo
echo "친구에게 보낼 주소:"
echo "  $page/?server=wss://${page#https://}"
echo
echo "같은 방 코드를 넣으면 같은 방에 들어갑니다. 끝내려면 Ctrl-C를 누르십시오."
wait
