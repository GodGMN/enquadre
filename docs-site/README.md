# docs-site

the enquadre docs use fumadocs on next.js. the pages workflow publishes the
static export at `https://enquadre.micr.dev`. the build writes the search index
to `/api/search` and the docs index to `/llms.txt`.

## build

use node.js 22, npm, and python 3:

```sh
cd docs-site
npm ci
npm run typecheck
npm run build
npm run verify
```

`npm ci` runs `fumadocs-mdx` to generate content types. `npm run dev` opens the
development site on port 3000. `npm start` serves the export on port 3000.
