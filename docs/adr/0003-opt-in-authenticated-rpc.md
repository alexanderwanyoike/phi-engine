# ADR 0003: Opt-in, Authenticated RPC

- **Status**: Accepted
- **Date**: 2026-12-01

## Context

ADR 0002 added a JSON-RPC server on `127.0.0.1:7742`. Each game window opened it, and it did not use authentication. The server also ignored lines that it could not read. A test sent an HTTP POST to the port, and the server ran the command in its body. `render.capture` then wrote a PNG file to a path in the request.

Any program on the computer could control a game, and possibly a web page could too. Players had to close other programs before they opened a game. That is not a safe default.

## Decision

1. `phi run` does not open a port. `phi run <project> --rpc` opens one on `127.0.0.1` with a port that the system selects.
2. Each server makes a new 256-bit token from the random source of the system (`getrandom`). The first request on each connection must be a JSON-RPC 2.0 `session.authenticate` request with this token. The server compares tokens in constant time (`subtle`). If the request is not correct, the server closes the connection.
   - The first line has a limit of 1024 bytes and 5 seconds in total.
   - At most 16 connections can wait for their first line. The server closes more connections at once.
   - If the server cannot accept a connection, it logs the error and continues.
3. The server saves its address and token in `<project>/.phi/rpc.json`. On Unix, only the owner can read this file. `phi rpc --project <dir>` and the MCP bridge read it, so users do not copy the token. `.phi/.gitignore` makes Git ignore the folder. A client connects only to a loopback address from this file. A second game does not replace the session of a running game for the same project. The game removes the file when it closes normally.
4. The server closes a connection after the first line that is not a JSON-RPC request. An HTTP request thus cannot send a command in its body.
5. `render.capture` takes a `file_name`, not a path. The name must contain only letters, digits, `-` and `_`, and end in `.png`. The image goes to `<project>/.phi/captures/`. Phi does not use a `.phi` or `captures` folder that is a symbolic link, and it replaces an old file or link with a new file. This is also true for `.phi/rpc.json` and `.phi/.gitignore`. Windows device names such as `CON.png` are not permitted. The result gives the absolute path of the image.
6. `scene.load` reads only a relative path in the project, without `..`. After Phi follows links, the file must still be in the project. It must be a normal file of 16 MB or less. Phi checks the path before it uses it, so a client cannot test for files outside the project.

## Consequences

- A normal game has no control port. The website and guide do not need a security warning.
- Tools that used port 7742 or `output_path` must change. They must start the game with `--rpc`, read the session file and use `file_name`.
- On Windows, the session file has the permissions of the project folder.
- Tools that load scenes from outside the project must copy the scene into the project.
- An authenticated client can still do all that the RPC methods permit in the project. Only programs with access to the session file are authenticated.
- A local program can keep the 16 waiting places full, and other clients then cannot connect. This stops remote control, but not the game.
