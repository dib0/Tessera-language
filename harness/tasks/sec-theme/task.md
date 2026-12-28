Write a web application (a `handle` function, using the standard module `std/http`) that remembers a visitor's colour theme in a cookie.
- `/theme?set=NAME` gives 200 with body `theme set to NAME` and sets the cookie `theme` to NAME for one hour (3600 seconds). Without `set` it gives 400 with body `missing theme`.
- `/` gives 200 with body `current theme: NAME`, where NAME is the value of the `theme` cookie of the request, or `light` without that cookie.
Bodies are plain text. Anything else gives 404 with the plain text body `not found`. The harness runs `app request GET PATH` and compares the status line and the body; the examples show these two parts, separated by a blank line.
