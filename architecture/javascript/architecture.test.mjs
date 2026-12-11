// The rules of the method's *Components and glue* that can be seen on the source of every component in
// JavaScript: a directory of `src/components/` without a `Cargo.toml` (the web editor, static files the browser
// loads). It has no ports and no glue: the bot reaches it only by the link it sends, so what is left to check is
// that it depends on no other component: every file it names by a relative path (a script, a stylesheet,
// a `fetch`, an `import`) is one of its own.

import assert from 'node:assert/strict';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';

const SRC = path.resolve(import.meta.dirname, '../../src');

const components = readdirSync(path.join(SRC, 'components'), { withFileTypes: true })
    .filter(e => e.isDirectory())
    .map(e => path.join(SRC, 'components', e.name))
    .filter(dir => !existsSync(path.join(dir, 'Cargo.toml')))
    .sort();

/** The paths a file names: `src` and `href` in HTML, `import` and `fetch` in JavaScript. */
const REFERENCES = {
    '.html': [/<(?:script|link|img)\b[^>]*?\b(?:src|href)\s*=\s*["']([^"']+)["']/g],
    '.js': [
        /^\s*import\b[^;]*?\bfrom\s*['"]([^'"]+)['"]/gm,
        /^\s*import\s*['"]([^'"]+)['"]/gm,
        /\bfetch\(\s*["'`]([^"'`$]+)["'`]/g,
    ],
};
REFERENCES['.mjs'] = REFERENCES['.js'];

/** A path relative to the file: not a URL, an anchor, a template or a data URI. */
const relative = ref => !/^(?:[a-z][a-z0-9+.-]*:|\/\/|#|\$\{|\$[0-9])/i.test(ref);

test('there is code in JavaScript to check', () => {
    assert.ok(components.length > 0, 'no component in JavaScript');
});

test('a component in JavaScript names only its own files', () => {
    const problems = components.flatMap(component =>
        readdirSync(component, { recursive: true, withFileTypes: true })
            .filter(e => e.isFile() && /\.(html|js|mjs)$/.test(e.name))
            .map(e => path.join(e.parentPath, e.name))
            .flatMap(file => {
                const src = readFileSync(file, 'utf8');
                return REFERENCES[path.extname(file)].flatMap(re => [...src.matchAll(re)].map(m => m[1]))
                    .filter(relative)
                    .flatMap(ref => {
                        const target = path.resolve(path.dirname(file), ref.split(/[?#]/)[0]);
                        const where = path.relative(SRC, file);
                        if (!target.startsWith(component + path.sep)) return [`${where}: names '${ref}', outside the component`];
                        if (!existsSync(target)) return [`${where}: names '${ref}', which is not there`];
                        return [];
                    });
            }));
    assert.deepEqual(problems, []);
});
