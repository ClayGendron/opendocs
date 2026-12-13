# Slides and presentations

[Open a three-slide field briefing](../../spec/examples/estuary-slides.html). Try Notes, then Present. Step through to the last slide and advance twice to reveal the two survey steps.

## Write a deck

Run these examples in a POSIX shell with opendocs and jq. The first ID names the slide. A separate heading ID lets you change the title without replacing the rest of the slide.

```sh
cover=$(opendocs create talk.html --type slide --title "Estuary survey")
slide=$(opendocs insert talk.html --after "$cover" --tag section --text "Next steps")
heading=$(opendocs --json outline talk.html | jq -r '.data.blocks[1].children[0].id')
point=$(opendocs insert talk.html --after "$heading" --text "Return after rain")
opendocs restyle talk.html "$point" --token odoc-fragment
opendocs insert talk.html --after "$point" --tag aside --text "Ask about sampling depth."
```

Add `--aspect 4:3` at creation for a narrower screen. The default is 16:9. Use [image insertion](images.md) after a heading or paragraph to add a chart. Give a slide the `odoc-cover` or `odoc-slide` style and try `odoc-lead` or `odoc-callout` on a paragraph. Each restyle replaces the previous token.

## Rehearse and rearrange

Select a slide and press P to present. Right Arrow, Page Down or a click advances the show. Left Arrow and Page Up go back. Home and End jump to the first and last slides. Escape returns to the overview. Notes are part of the shared file and anyone with a copy can read them.

```sh
opendocs move talk.html "$slide" --before "$cover"
opendocs edit talk.html "$heading" --text "After the rain"
opendocs outline talk.html
```

Removing a section also removes its contents. Keep at least one slide, a heading first on each and at most one notes block per slide.

## Export and check

```sh
opendocs validate talk.html
opendocs render talk.html --slide "$slide" --out example.png
opendocs render talk.html --out talk.pdf
```

Open the image and PDF. Check the edges of the chart and the final line on each page. Split crowded slides before sharing. Export uses an installed Chromium-family browser. You can also print to PDF from the browser. Files open offline and stay readable without JavaScript. The [profile](../../spec/interactive.md) is proposed for v0.1.
