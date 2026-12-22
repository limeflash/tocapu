// Loaded by Node before a language server (`--require`, src/lang.rs). A tsconfig.json can name modules
// that the server loads and runs; only code from where the servers are installed may be loaded here.
// `import()` does not pass here: the servers load what a project names with `require` only (checked in
// TypeScript 6.0, typescript-language-server 6.1, Vue tools 3.4).
'use strict';
const fs = require('fs');
const path = require('path');
const { Module } = require('module');

const real = (file) => {
    try {
        file = fs.realpathSync.native(file);
    } catch {
        file = path.resolve(file);
    }
    return process.platform === 'win32' ? file.toLowerCase() : file;
};
const roots = (process.env.TOCAPU_NODE_ROOTS || '')
    .split(path.delimiter)
    .filter(Boolean)
    .map((root) => real(root) + path.sep);
const load = Module.prototype.load;
Module.prototype.load = function (file) {
    // Node only parses a .json file.
    if (path.extname(file) !== '.json' && !roots.some((root) => real(file).startsWith(root))) {
        throw new Error(
            `tocapu does not load ${file}: it is not part of the language server. For projects you trust, write "typescript.use_project = true" in the config of tocapu`,
        );
    }
    return load.apply(this, arguments);
};
