# ADR 0003: Opt-in, Authenticated RPC

- **Status**: Accepted
- **Date**: 2026-12-01

## Context

ADR 0002 added a JSON-RPC server on `127.0.0.1:7742`. Each game window opened it, and it did not use authentication. The server also ignored lines that it could not read. A test sent an HTTP POST to the port, and the server ran the command in its body. `render.capture` then wrote a PNG file to a path in the request.

Any program on the computer could control a game, and possibly a web page could too. Players had to close other programs before they opened a game. The default was not safe.

## Decision

1. `phi run` does not open a port. `phi run <project> --rpc` opens one on `127.0.0.1` with a port that the system selects.
2. Each server makes a new 256-bit token from the random source of the system (`getrandom`). The first request on each connection must be a JSON-RPC 2.0 `session.authenticate` request with this token. The server compares tokens in constant time (`subtle`). If the request is not correct, the server closes the connection.
   - The first line has a limit of 1024 bytes, also when it ends with a newline, and 5 seconds in total.
   - At most 16 connections can wait for their first line. The server sends a "busy" error to more connections and closes them.
   - If the server cannot accept a connection, it logs the error and continues.
3. The server saves its address and token in `<project>/.phi/rpc.json`. On Unix, only the owner can read this file. `phi rpc --project <dir>` and the MCP bridge read it, so users do not copy the token. `.phi/.gitignore` makes Git ignore the folder. A client connects only to a loopback address from this file. A second game does not replace the session of a running game for the same project. While the game runs, it holds an OS lock on `.phi/rpc.lock` (`File::try_lock`). A second game cannot get this lock, and the OS releases it when the game stops, also after a crash. `phi rpc` and the MCP bridge connect only while a game holds the lock, so a different program on an old port cannot act as the game. The client has one time limit of 2 seconds and a size limit of 1024 bytes for the login reply. The game removes the session file when it closes normally, but only if the file is still its own.
4. The server closes a connection after the first line that is not a JSON-RPC request. Thus, an HTTP request cannot send a command in its body. After the login, each request must also use JSON-RPC 2.0.
5. `render.capture` takes a `file_name`, not a path. The name must contain only letters, digits, `-` and `_`, and end in `.png`. The image goes to `<project>/.phi/captures/`. Phi does not use a `.phi` or `captures` folder that is a symbolic link, and it writes each file as a new file with `create_new`, which does not follow a link. This is also true for `.phi/rpc.json` and `.phi/.gitignore`. A capture is encoded in memory before Phi writes it. Windows device names such as `CON.png` and `COM0.png` are not permitted. A capture without parameters uses `viewport.png`. The result gives the absolute path of the image.
6. `scene.load` reads only a relative path in the project, without `..`. After Phi follows links, the file must still be in the project. It must be a normal file of 16 MB or less. Phi checks the path before it uses it, and it gives the same error for each path that it cannot resolve to a normal file in the project. Thus, a client cannot test for files outside the project, also through a link in the project. Phi opens the file without waiting, and checks that the open file is a normal file.

## Consequences

- A normal game has no control port. The website and guide do not need a security warning.
- Tools that used port 7742 or `output_path` must change. They must start the game with `--rpc`, read the session file and use `file_name`.
- On Windows, the session file has the permissions of the project folder.
- Tools that load scenes from outside the project must copy the scene into the project.
- An authenticated client can still do all that the RPC methods permit in the project. Only programs with access to the session file are authenticated.
- If a person or a tool such as `git clean -fdX` removes `.phi` while a game runs, the lock is on a removed file. A second game can then start, and tools cannot reach the first game.
- On Windows, Phi does not check for a link or junction at `.phi/rpc.lock`. On a network or shared folder, the OS lock can fail or be local only. Then `phi run --rpc` stops with the OS error.
- A local program can keep the 16 waiting places full, and other clients then cannot connect. This stops remote control, but not the game.
- Phi does not check the owner of `.phi`. A different user who can write in the project folder can change its files.
- A local program that can write in the project can replace a folder or link between a check and a read or write. Phi does not use folder handles (`openat`) yet.
