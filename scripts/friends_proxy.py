"""터널 하나로 페이지와 게임 서버를 함께 내보내는 작은 중계기입니다.

실행: python3 scripts/friends_proxy.py LISTEN_PORT PAGE_PORT GAME_PORT
연결의 첫 요청이 WebSocket으로 바꾸는 요청이면 게임 서버로, 아니면 페이지를 내보내는 서버로 그대로 넘깁니다.
"""

import asyncio
import sys


async def pipe(reader, writer):
    try:
        while data := await reader.read(65536):
            writer.write(data)
            await writer.drain()
    except (ConnectionError, asyncio.CancelledError):
        pass
    finally:
        writer.close()


async def serve(reader, writer, page_port, game_port):
    try:
        head = await reader.readuntil(b"\r\n\r\n")
    except (asyncio.IncompleteReadError, asyncio.LimitOverrunError, ConnectionError):
        writer.close()
        return
    port = game_port if b"upgrade: websocket" in head.lower() else page_port
    try:
        there_reader, there_writer = await asyncio.open_connection("127.0.0.1", port)
    except OSError:
        writer.close()
        return
    there_writer.write(head)
    await asyncio.gather(pipe(reader, there_writer), pipe(there_reader, writer))


async def main(listen_port, page_port, game_port):
    handler = lambda reader, writer: serve(reader, writer, page_port, game_port)
    server = await asyncio.start_server(handler, "127.0.0.1", listen_port)
    async with server:
        await server.serve_forever()


if __name__ == "__main__":
    asyncio.run(main(*(int(port) for port in sys.argv[1:4])))
