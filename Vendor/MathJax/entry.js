// Browser-free and synchronous. No autoload, HTML extensions, or require macros.
const {mathjax} = require("mathjax-full/js/mathjax.js");
const {TeX} = require("mathjax-full/js/input/tex.js");
const {SVG} = require("mathjax-full/js/output/svg.js");
const {liteAdaptor} = require("mathjax-full/js/adaptors/liteAdaptor.js");
const {RegisterHTMLHandler} = require("mathjax-full/js/handlers/html.js");
require("mathjax-full/js/input/tex/ams/AmsConfiguration.js");
const adapter = liteAdaptor();
RegisterHTMLHandler(adapter);
globalThis.typeset = tex => {
    const page = mathjax.document("", {
        InputJax: new TeX({packages: ["base", "ams"], maxBuffer: 4096, maxMacros: 200}),
        OutputJax: new SVG({fontCache: "none"}),
    });
    const root = page.convert(tex, {display: true, em: 22, ex: 11});
    return adapter.innerHTML(root);
};
