Title: Where can fonts live under v0.1?
Status: complete
Date: 2026-12-13
Owner: Codex
Summary: Clay confirmed the engine policy. The format currently excludes embedded font faces.

## Owner direction, 2026-12-13

Clay reaffirmed that no product may bundle Chromium or any browser engine.
Download size takes priority. Bundle fonts, restrict CSS and compare
WebKit and Chromium line endings and page boundaries in CI. Aim for
identical breaks. Pixel identity remains outside the goal.

## Where can this work today?

The proposal identifies WebView2, WebKitGTK and WKWebView as different
renderers. Inspecting format §3.2 shows that only @page and @media are
permitted. An embedded @font-face would fail ODOC-R006, and web files
cannot inject JavaScript fonts (D-0001). Moving the font to the editor
and making it available to the test engines preserves both constraints.
A standalone reader without that font will use the fallback stack.
Measure that separately. Do not claim portable font metrics on machines
without the font. Section 11 includes all theme bytes in the 20 KB budget.
