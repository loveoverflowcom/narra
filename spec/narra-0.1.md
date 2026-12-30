# Narra Format 0.1

**Status:** Draft. Anything here may change before 0.1 is released.

Narra is an open, text-first format for short stories told scene by scene. One
`.narra` file holds real text, still images, audio and a timeline, and can be
watched, read or studied.

The key words MUST, MUST NOT, SHOULD and MAY are to be interpreted as described
in RFC 2119. Rationale lives in [`docs/decisions`](../docs/decisions/README.md),
not here.

## 1. Terms

- **Package**: the set of files that make up one story.
- **Container**: the ZIP archive that carries a package.
- **Story document**: `story.json`, the timeline.
- **Text document**: an HTML file holding every human-readable word of the story
  in one language.
- **Player**: software that presents a package. **Validator**: software that
  reports whether a package conforms.

## 2. Container

1. A `.narra` file is a ZIP archive.
2. The first entry MUST be `mimetype`: stored uncompressed, with no extra field,
   and containing exactly `application/vnd.narra+zip` with no trailing newline.
   The media type is therefore readable at byte offset 38.
3. Entries MUST use the *stored* or *deflate* method and MUST NOT be encrypted.
   Already-compressed media SHOULD be stored.
4. Readers MUST ignore directory entries.

### 2.1 Paths

A package path is one or more segments joined by `/`. Each segment matches
`[A-Za-z0-9_-][A-Za-z0-9._-]*`, and the whole path is at most 255 characters.
Paths MUST be unique when compared without regard to ASCII case.

This rules out `..`, absolute paths, URLs, percent-encoding and Unicode
normalization differences. Every reference to a file, in any document, is a
package path relative to the package root.

### 2.2 Well-known files

| Path | Required | Purpose |
| --- | --- | --- |
| `mimetype` | yes, container only | Identifies the format |
| `manifest.json` | yes | Metadata and resource list (section 3) |
| `story.json` | yes | Timeline (section 5) |

A package that is not in a ZIP container, such as a source directory or files
served over HTTP, has the same paths and no `mimetype`.

## 3. Manifest

`manifest.json` is a [Readium Web Publication Manifest][rwpm] with these
additional rules:

1. `metadata.title` MUST be present. Title, author, language and identifier are
   stated only here.
2. `readingOrder` MUST contain exactly one link: the primary text document.
   Translations are listed in that link's `alternate`.
3. Every text document link MUST have `type` `text/html` and a single BCP 47
   `language`. No two may share a language.
4. `resources` MUST list every image and audio file the story uses, each with a
   `type`. Any other file, such as a font, SHOULD be listed too.
5. Every `href` in `readingOrder` and `resources` MUST be a package path to an
   existing file. Remote resources are not allowed.

A player chooses the text document that best matches the reader's preferred
language and falls back to the primary one.

[rwpm]: https://readium.org/webpub-manifest/

## 4. Text documents

A text document is HTML that an HTML parser and an XML parser read as the same
tree, apart from whitespace and control characters. It is UTF-8, begins with `<!DOCTYPE html>`, and is well-formed XML with no
comments, CDATA sections, processing instructions or namespaces. Void elements are self-closed
(`<br/>`); all other elements have an explicit end tag.

Only these elements are allowed:

| Element | Allowed parent |
| --- | --- |
| `html` | (root) |
| `head`, `body` | `html` |
| `meta`, `title` | `head` |
| `section`, `h1`, `h2`, `h3`, `p`, `blockquote`, `hr` | `body`, `section`, `blockquote` |
| `br`, `span`, `em`, `strong`, `i`, `b`, `ruby` | `h1`, `h2`, `h3`, `p`, `span`, `em`, `strong`, `i`, `b`, `ruby`, `rt` |
| `rt`, `rp` | `ruby` |

`html` contains one `head` and then one `body`, with nothing but whitespace
between them. `head` has no text of its own.

Only these attributes are allowed: `id`, `lang`, `dir`, `hidden`, and `charset`
on `meta`, whose value is `utf-8`. An `id` MUST be unique in its document. There are no scripts, styles,
links or embedded media.

Every text document in a package MUST contain every `id` that the story document
refers to, on a descendant of `body`. An element referred to by `text.ref` MUST
NOT have a `hidden` attribute on itself or any ancestor; an element referred to
by `image.altRef` MAY have `hidden` on itself or an ancestor. Every referenced
element SHOULD contain non-whitespace text that is not inside a `hidden`
descendant of that element. Whitespace here means characters with the Unicode
`White_Space` property.

## 5. Story document

`story.json` is a UTF-8 JSON object. It contains no human-readable text, so
adding a language never changes it. [`schema/story-0.1.schema.json`][schema]
describes its structure; this section adds the rules a schema cannot express.

[schema]: ../schema/story-0.1.schema.json

```json
{
  "version": "0.1",
  "canvas": { "w": 1080, "h": 1920 },
  "durationMs": 3000,
  "scenes": [
    {
      "id": "s1",
      "startMs": 0,
      "endMs": 3000,
      "image": { "src": "img/01.webp", "altRef": "s1-image" },
      "motion": { "type": "zoom", "from": 1, "to": 1.06 },
      "fx": [{ "type": "grain", "amount": 0.3 }],
      "text": { "ref": "s1", "in": { "type": "blur", "durationMs": 800 } },
      "transition": { "type": "dissolve", "durationMs": 600 }
    }
  ],
  "audio": [{ "src": "audio/music.m4a", "startMs": 0, "gainDb": -12 }]
}
```

All times are integer milliseconds from 0 to 4294967295, written without a
fraction or exponent. Members not marked optional are required.

| Member | Meaning |
| --- | --- |
| `version` | Format version, `"0.1"` |
| `canvas.w`, `canvas.h` | Logical size, 1 to 8192. Sets the aspect ratio |
| `durationMs` | Length of the story |
| `scenes` | One or more scenes, in time order |
| `audio` | Optional list of audio tracks |

### 5.1 Scenes

| Member | Meaning |
| --- | --- |
| `id` | Unique among scenes; matches `[A-Za-z][A-Za-z0-9_-]*` |
| `startMs`, `endMs` | The half-open interval [`startMs`, `endMs`) |
| `image.src` | Optional image, scaled to cover the canvas and centred |
| `image.altRef` | Optional `id` of the image description in the text document's `body` (MAY be `hidden`). SHOULD be present |
| `motion` | Optional image motion |
| `fx` | Optional list of visual effects, applied in order |
| `text.ref` | Optional `id` of the scene's text in the text document's `body` (MUST NOT be `hidden`) |
| `text.in` | Optional effect as the text appears |
| `transition` | Optional transition from the previous scene into this one |

Scenes tile the timeline: the first starts at 0, each later scene starts where
the previous one ends, every scene has `endMs` greater than `startMs`, and the
last ends at `durationMs`.

The canvas is black where nothing is drawn.

### 5.2 Effects

Each effect is an object with a `type`. Other members depend on the type.

| Used in | `type` | Members |
| --- | --- | --- |
| `motion` | `zoom` | `from`, `to`: scale about the canvas centre, 1 to 4 |
| `fx` | `grain` | `amount`: 0 to 1 |
| `text.in` | `blur` | `durationMs`: at least 1 and at most the scene's length |
| `transition` | `dissolve` | `durationMs`: at least 1 and at most the scene's length |

An effect states intent. How it looks in detail is up to the player.

### 5.3 Audio

| Member | Meaning |
| --- | --- |
| `src` | Audio file |
| `startMs` | When the track starts; less than the story's `durationMs` |
| `gainDb` | Optional attenuation, -60 to 0. Default 0 |

Tracks that overlap are mixed. A track plays once and stops at its own end or at
the end of the story, whichever is first.

## 6. Playback state

`state_at(t)` maps a time to everything a player needs to draw one frame. It
depends only on the story document and `t`. Seeking, playing and exporting
therefore give the same frame for the same `t`.

Let `t` be clamped to `durationMs`. The **active scene** is the last scene whose
`startMs` is at most `t`. Let `local = t - startMs` and
`p = local / (endMs - startMs)`.

- **Zoom** scale is `from × (1 - p) + to × p`. Without motion, scale is 1.
- **Text entry** is active while `local < durationMs` of `text.in`, with progress
  `local / durationMs`. Text is fully visible when no entry is active.
- **Transition** is active while `local < durationMs` of `transition`, with
  progress `local / durationMs`. It goes from the previous scene, held in its
  state at `local = endMs - startMs`, to the active scene. For the first scene it
  goes from an empty canvas.
- **Audio** track is active when its `startMs` is at most `t`, at position
  `t - startMs`. A position past the end of the media is silent.

A scene never depends on another scene except as the source of a transition. A
player that does not have the previous scene treats it as an empty canvas.

The JSON form used by the conformance fixtures is:

```json
{
  "timeMs": 3300,
  "scene": {
    "id": "s2",
    "image": { "src": "img/02.webp", "altRef": "s2-image", "scale": 1.006 },
    "fx": [{ "type": "grain", "amount": 0.3 }],
    "text": { "ref": "s2", "in": { "type": "blur", "progress": 0.375 } }
  },
  "transition": {
    "type": "dissolve",
    "progress": 0.5,
    "from": {
      "id": "s1",
      "image": { "src": "img/01.webp", "altRef": "s1-image", "scale": 1.06 },
      "fx": [{ "type": "grain", "amount": 0.3 }],
      "text": { "ref": "s1", "in": null }
    }
  },
  "audio": [{ "src": "audio/music.m4a", "positionMs": 3300, "gainDb": -12 }]
}
```

`transition.from` has the same shape as `scene`. An absent value is `null`, or
`[]` for a list. Numbers are IEEE 754 doubles; two states match when every number
differs by at most 1e-9.

## 7. Presentation modes

| Mode | Behaviour |
| --- | --- |
| Watch | The clock drives `state_at(t)` |
| Read | Scenes in order as a scrolling document. Ignores all times, motion and audio |
| Study | The reader advances scene by scene. Has no story data of its own in 0.1 |

In every mode, a player MUST show a scene's text even when its image, audio or
effects fail or are unsupported. It MUST expose text and image descriptions to
assistive technology and SHOULD drop motion when the reader asks for reduced
motion.

## 8. Media

| Kind | Players MUST support | Players MAY support |
| --- | --- | --- |
| Image | WebP (`image/webp`) | AVIF (`image/avif`) |
| Audio | AAC-LC in MP4 (`audio/mp4`) | Opus (`audio/ogg`) |

## 9. Compatibility

1. While the major version is 0, a reader MUST reject a story document whose
   `version` it does not know. Any 0.x version may break an earlier one.
2. From 1.0, a reader MUST accept any document with a major version it supports.
3. A reader MUST ignore members it does not know, and MUST treat an effect whose
   `type` it does not know as absent. Validators SHOULD warn about both.
4. This specification will never define a member or type that starts with `x-`.
   Use that prefix for private extensions.

## 10. Security

Packages are untrusted input.

- Readers MUST reject containers that break section 2 and MUST NOT resolve a
  reference outside the package.
- Players MUST NOT insert a text document that breaks section 4 into a page, and
  MUST NOT fetch remote resources on behalf of a package.
- Readers SHOULD limit the entry count and the total uncompressed size, measured
  while reading and not taken from ZIP headers. The reference implementation
  allows 4096 entries and 512 MiB.

## Appendix A. Diagnostics

Validators SHOULD use these codes. A location is a JSON Pointer, prefixed with
`file#` when it refers to a package.

### A.1 Story document

| Code | Severity | Meaning |
| --- | --- | --- |
| `malformed` | error | Not JSON, or a member is missing or has the wrong type |
| `unsupported-version` | error | Unknown `version` |
| `out-of-range` | error | A number is outside its allowed range, or `scenes` is empty |
| `invalid-id` | error | An `id`, `ref` or `altRef` breaks the id syntax |
| `duplicate-id` | error | Two scenes share an `id` |
| `invalid-path` | error | Not a package path |
| `invalid-timeline` | error | Scenes do not tile the timeline |
| `effect-too-long` | error | An effect lasts longer than its scene |
| `alt-missing` | warning | An image has no `altRef` |
| `unknown-field` | warning | Unknown member, ignored |
| `unknown-type` | warning | Unknown effect type, ignored |

### A.2 Package

| Code | Severity | Meaning |
| --- | --- | --- |
| `file-missing` | error | A required or declared file does not exist |
| `invalid-manifest` | error | The manifest breaks section 3 |
| `invalid-text` | error | A text document breaks section 4 |
| `text-ref-missing` | error | A text document lacks an `id` the story refers to |
| `text-hidden` | error | A referenced element is outside `body`, or a `text.ref` target is `hidden` |
| `text-empty` | warning | A referenced element has no non-whitespace text |
| `resource-undeclared` | error | The story uses a file that `resources` does not list |
| `file-unlisted` | warning | A file is in the package but not in the manifest |
| `non-baseline-media` | warning | Players are not required to support this media type |
