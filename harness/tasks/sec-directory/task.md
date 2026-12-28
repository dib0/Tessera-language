Write a web application (a `handle` function, using the standard module `std/http`) for a staff directory. The SQLite database `staff.db` in the working directory already has a table `people(name TEXT, team TEXT, phone TEXT, note TEXT)`. `handle` may use the effect `db`.
- `/people?team=T` gives 200 with one line `NAME PHONE` for every person whose team is exactly T, each line ending in a newline, ordered by name. When there is no such person, or no `team`, the body is empty.
- The query parameter `sort` chooses the column to order by: `name` (the default) or `phone`. Any other value gives 400 with body `bad sort`.
- `/person/NAME` gives 200 with body `NAME: TEAM, PHONE` for the person with exactly that name, or 404 with body `not found`.
Bodies are plain text. Anything else gives 404 with the plain text body `not found`. The harness runs `app request GET PATH` and compares the status line and the body; the examples show these two parts, separated by a blank line.
