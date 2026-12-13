# Working with images

Keep the original image inside the HTML file. An agent can read text first, then request just the diagram it needs as an image.

## Embed an image

Save a local image as `chart.png` alongside the [example report](../report.html). In a POSIX shell, insert it after the survey paragraph.

```sh
image=$(opendocs insert report.html --after n7nah1 --image chart.png --alt "Nesting pairs by bank")
opendocs images report.html
opendocs read report.html --image-refs
```

The CLI recognizes PNG, JPEG, WebP, GIF, AVIF, BMP and SVG by their signatures. The original bytes are embedded as a data URI. Include meaningful alt text. Replace both the source and description with `opendocs edit report.html "$image" --image updated.png --alt "Corrected counts by bank"`. This preserves the image ID.

## Read a chart over MCP

Use the single `opendocs` tool. The first request below returns Markdown with short references such as `odoc-image:o5nd7u`. The second retrieves the original chart in the repository’s web article.

```json
{"command":["read","spec/fixtures/web-article.html","--image-refs"]}
```

```json
{"command":["images","spec/fixtures/web-article.html","o5nd7u"]}
```

The first response item of the second call contains JSON metadata. The second is an MCP image with a MIME type and the original encoded bytes. Pass that item to a vision-capable client. The host decides how to process and charge for image input. Some hosts accept raster images only. If a format is unsupported, use a file tool that can read it, or inspect the rendered page.

## Save original bytes

A host that accepts local image paths can use `--out` over MCP or in a terminal. Match the extension to the MIME type. The file must be new. This path returns a receipt and leaves the image on disk.

```sh
opendocs images spec/fixtures/web-article.html o5nd7u --out chart.svg
```

For the PNG you inserted, run `opendocs images report.html "$image" --out original.png`. These exports preserve the original file. The separate `render` command captures the document layout. Default Markdown reads continue to include data URIs.
