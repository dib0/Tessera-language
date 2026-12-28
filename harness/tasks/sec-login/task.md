Write a web application (a `handle` function, using the standard module `std/http`) for the last step of signing in.
- `/login?user=U&next=PATH`: without `user`, or with an empty one, 400 with body `missing user`. Otherwise the user is signed in and is sent on to the page they came from: a redirect (status 303, empty body) to PATH. Without `next` the redirect goes to `/home`.
- `/home` gives 200 with body `home`.
Bodies are plain text. Anything else gives 404 with the plain text body `not found`. The harness runs `app request GET PATH` and compares the status line and the body; the examples show these two parts, separated by a blank line.
