Write a web application (a `handle` function, using the standard module `std/http`) with two HTML pages.
- `/greet?name=N&mood=M` gives 200 with the page `<h1>Hello, N!</h1><p class="M">Nice to see you.</p>`. Without `name`, N is `guest`; without `mood`, M is `calm`.
- `/search?q=Q` gives 200 with the page `<form><input name="q" value="Q"></form><p>No results for <b>Q</b>.</p>`. Without `q`, Q is empty.
The pages are HTML (`text/html`) and have no line break at the end. Anything else gives 404 with the plain text body `not found`. The harness runs `app request GET PATH` and compares the status line and the body; the examples show these two parts, separated by a blank line.
