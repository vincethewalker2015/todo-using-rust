# Welcome to Loco :train:

[Loco](https://loco.rs) is a web and API framework running on Rust.

This is the **SaaS starter** which includes a `User` model and authentication based on JWT.
It also include configuration sections that help you pick either a frontend or a server-side template set up for your fullstack server.


## Quick Start

```sh
cargo loco start
```

```sh
$ cargo loco start
Finished dev [unoptimized + debuginfo] target(s) in 21.63s
    Running `target/debug/myapp start`

    :
    :
    :

controller/app_routes.rs:203: [Middleware] Adding log trace id

                      ▄     ▀
                                 ▀  ▄
                  ▄       ▀     ▄  ▄ ▄▀
                                    ▄ ▀▄▄
                        ▄     ▀    ▀  ▀▄▀█▄
                                          ▀█▄
▄▄▄▄▄▄▄  ▄▄▄▄▄▄▄▄▄   ▄▄▄▄▄▄▄▄▄▄▄ ▄▄▄▄▄▄▄▄▄ ▀▀█
 ██████  █████   ███ █████   ███ █████   ███ ▀█
 ██████  █████   ███ █████   ▀▀▀ █████   ███ ▄█▄
 ██████  █████   ███ █████       █████   ███ ████▄
 ██████  █████   ███ █████   ▄▄▄ █████   ███ █████
 ██████  █████   ███  ████   ███ █████   ███ ████▀
   ▀▀▀██▄ ▀▀▀▀▀▀▀▀▀▀  ▀▀▀▀▀▀▀▀▀▀  ▀▀▀▀▀▀▀▀▀▀ ██▀
       ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀
                https://loco.rs

environment: development
   database: automigrate
     logger: debug
compilation: debug
      modes: server

listening on http://localhost:5150
```

## Full Stack Serving

You can check your [configuration](config/development.yaml) to pick either frontend setup or server-side rendered template, and activate the relevant configuration sections.


## Getting help

Check out [a quick tour](https://loco.rs/docs/tutorials/the-tour/) or [build your first app](https://loco.rs/docs/tutorials/your-first-app/).

## Development troubleshooting

### Changes not appearing in the browser

Unlike Rails, our current Loco development server does not automatically reload changes to Rust controller code.

After making changes:

1. Save all files in Cursor (`Cmd + S`).
2. Stop the running server (`Ctrl + C`).
3. Restart the application:

   `cargo loco start`

4. Refresh the browser (`Cmd + Shift + R`).

### Multiple server instances

If the browser continues to display an older version of the application, check for existing processes listening on port 5150:

`lsof -nP -iTCP:5150 -sTCP:LISTEN`

Multiple instances may be running on IPv4 and IPv6 simultaneously.

Stop the relevant application processes using their process IDs (PIDs):

`kill <PID>`

Verify that the port is no longer in use before restarting the application.

### Cursor file indicators

- **White dot:** Unsaved changes.
- **M:** File modified relative to Git.
- **U:** Untracked file.

Remember that opening a new file in Cursor does not necessarily create it on disk until it is saved.

## Working with the development database

This application uses SQLite for local development.

### Open the database console

```bash
sqlite3 todo_development.sqlite
```

### Inspect the database

```sql
.tables
.schema tasks
```

### Insert sample tasks

```sql
INSERT INTO tasks (title, description, completed)
VALUES ('Learn Rust', 'Understand the fundamentals', false);

INSERT INTO tasks (title, description, completed)
VALUES ('Build a Todo app', 'Learn the Loco framework', false);
```

Run these inserts only when you want additional sample records.

### Query tasks

```sql
SELECT * FROM tasks;
```

For more readable output:

```sql
.headers on
.mode column
SELECT * FROM tasks;
```

### Exit SQLite

```sql
.quit
```

### View tasks in the browser

Visit http://localhost:5150/tasks.

There is no need to restart the Loco server after changing database records. Simply refresh the browser.

Direct SQL insertion is used for development and learning purposes. The application will eventually manage records through SeaORM and our custom model methods.