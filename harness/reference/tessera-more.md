# Tessera language reference: more

This file adds to `tessera.md` what a command-line program or a web application does not need: bit operations, cryptographic primitives, windows, sound, the modules for games, the web page effect `page`, and the operations of `tessera1 edit`.

## More built-in functions

| Function | Signature |
|---|---|
| `bit_and`, `bit_or`, `bit_xor` | `(a: Int, b: Int) -> Int` (64-bit two's complement; `bit_and(-1, 255)` is `255`) |
| `shift_left`, `shift_right` | `(value: Int, amount: Int) -> Int` (amount 0 to 63; `shift_left` is a runtime error when bits would be lost, so sign-extend with `if v >= 32768 { v - 65536 } else { v }`; `shift_right` is arithmetic: `shift_right(-5, 1)` is `-3`) |
| `sha256`, `hmac_sha256`, `equal_constant_time` | `(data: Bytes) -> Bytes`; `(key: Bytes, message: Bytes) -> Bytes`; `(a: Bytes, b: Bytes) -> Bool` |
| `sha512`, `hmac_sha512`, `hkdf_sha256` | `(data: Bytes) -> Bytes`; `(key: Bytes, message: Bytes) -> Bytes`; `(secret: Bytes, salt: Bytes, info: Bytes, length: Int) -> Bytes` |
| `aead_seal`, `aead_open` | ChaCha20-Poly1305: `(key: Bytes, nonce: Bytes, plaintext: Bytes, associated: Bytes) -> Bytes`; `(key, nonce, sealed, associated) -> Option[Bytes]` (32-byte key, 12-byte nonce never reused; prefer `std/crypto`) |
| `rgb` | `(red: Int, green: Int, blue: Int) -> Int` (a color, each part 0 to 255) |

## Windows and sound

Windows (`uses ui`, one window; X11 on unix, GDI on Windows, same functions and same key names): `open_window(title, width, height)`, `fill_rectangle(x, y, w, h, color)`, `draw_line(x1, y1, x2, y2, thickness, color)`, `draw_circle(x, y, radius, thickness, color)`, `fill_circle(x, y, radius, color)`, `draw_text(x, y, text, color)`, `text_width(text)`, `draw_pixels(x, y, width, colors, scale)` (a whole image of `rgb` colors), `present()`; `next_event()` waits, `poll_event()` returns `Option[WindowEvent]` at once. `WindowEvent` is `.Click(x, y, button)`, `.Key(name)`, `.KeyUp(name)` or `.Close`. Key names: `"a"`, `"A"`, `"7"`, `" "`, `"Escape"`, `"Enter"`, `"Backspace"`, `"Tab"`, `"Left"`, `"Up"`, `"Right"`, `"Down"`, `"Shift"`, `"Control"`, `"Alt"`, `"F1"` to `"F12"`, `"Delete"`, `"Home"`, `"End"`, `"PageUp"`, `"PageDown"`; `KeyUp` uses the lowercase letter. Drawing is off-screen until `present()`.

Sound (`uses audio`): `play_sound(samples: Bytes, rate: Int, volume: Int, pan: Int)` starts a sound and returns at once: 8-bit unsigned mono samples (128 is silence), rate 1,000 to 96,000, volume 0 to 100, pan -100 (left) to 100 (right); up to 16 at once. The sound goes to the sound card on Windows and to an audio player (`aplay` or `pw-cat`) on unix; without either, nothing is heard and the program continues.

## Modules for binary data, graphics and games

- `std/bytes`: `read_u16_le`, `read_i16_le`, `read_u32_le`, `read_i32_le` (`(data: Bytes, at: Int) -> Int`), `read_ascii(data, at, count) -> Text` (stops at a zero byte).
- `std/fixed`: 16.16 fixed point: `one()`, `from_int`, `floor_int`, `mul`, `div`, `abs`, `sine(index, count)`, `cosine(index, count)` (angle `2π · index / count`), `sine_table(count)`, `cosine_table(count)`.
- `std/palette`: `read(data: Bytes, at: Int) -> List[Int]` (256 colors from 768 RGB bytes, packed like `rgb`), `red`, `green`, `blue`.
- `std/ppm`: `encode(width, height, pixels: List[Int], palette: List[Int]) -> Bytes` (P6 image of palette indexes; write it with `write_bytes`).
- `std/raster`: `Image { width, height, pixels }` with `blank`, `from_pixels`, `fill`, `line`, `blit(image, source, x, y, transparent)`, `stretch(image, source, x, y, w, h, transparent)`, `remap(image, table)`, `Font` with `text` and `measure` (use as `set image = raster.fill(image, ...)`).
- `std/sound`: `Sound { samples, rate }`, `from_wav(bytes)`, `tone(hz, ms, loudness)`, `position(dx, dy, right_x, right_y, range) -> [volume, pan]`, `play(sound, volume, pan)` (`uses audio`; the built-in is `play_sound(samples, rate, volume, pan)`).
- `std/keys`: `Keys`, `none()`, `update(keys, event)`, `held(keys, name)`, `any_held(keys, names)`, `typed(keys, word)`, `forget_typed`, `release_all` (names compare in lower case).
- `std/plane`: fixed-point 2D geometry: `intersect`, `crosses`, `orient`, `circle_touches`, `direction`.
- `std/rng`: repeatable random numbers: `next(seed)`, `byte(seed)` and `roll(seed, low, high)`; the last two return `[value, next seed]`.

## Programs in a web page

The interpreter behind `tessera1 interpret` also runs programs in a browser through `browser/tessera.js`, where they may also use the effect `page` (the web page: `page_select(selector) -> List[PageElement]`, `element_select`, `element_text`/`set_element_text`, `element_attribute` (`-> Option[Text]`)/`set_element_attribute`/`remove_element_attribute`, `element_has_class`/`add_element_class`/`remove_element_class`, `set_element_style`, `create_element(tag)`, `append_element(parent, child)`, `insert_element_before(parent, child, before)`, `on_event(element, "click", handler)` and `on_timer(element, ms, handler)` with `handler: fn(PageEvent) -> Unit uses page`, `prevent_default()`, `page_confirm`, `copy_to_clipboard`, `media_matches`, `stored_text`/`store_text`). `create_element` refuses tags that run code or load a document (`script`, `style`, `link`, `meta`, `base`, `iframe`, `object`, `embed`, ...) and `set_element_attribute` refuses `on...` names (use `on_event`), `style` (use `set_element_style`), `srcdoc`, and for `href`, `src`, `action` and the like any address that is not `http:`, `https:`, `mailto:`, `tel:` or relative: each is runtime error R025. Each event runs the program again with only its handler, so keep state in the page (classes, attributes). `PageEvent` has `kind`, `element`, `target`, `x`, `y`, `width`, `height` (Float, relative to `element`), `key` and `pointer`.

## Typed edits

`tessera1 edit main.tes --op '{...}'` applies typed changes and writes nothing unless the whole program still checks; operations: `add_fn`/`add_item` (`source`, `after`), `replace_fn` (`name`, `source`), `remove_fn` (`name`), `rename_symbol` (`from`, `to`; `Type.variant` or `Type.field`, or a local with `fn`), `set_effect` (`fn`, `uses`), `add_match_arm` (`fn`, `match`, `arm`), `insert_stmt_after`/`insert_stmt_before`/`replace_stmt` (`fn`, `anchor`: the statement's canonical first line, `source`), `remove_stmt`; `"file"` selects a module.
