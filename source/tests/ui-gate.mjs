// Bramka spójności UI (tools/ui-gate.mjs, sdorpl/VizRS PLAN-ui U7): co jest zmianą wyglądu komponentu rdzenia.
//   node tests/ui-gate.mjs
import assert from 'node:assert/strict';
import { check, rules } from '../tools/ui-gate.mjs';

const props = (css) => check(css).map((b) => `${b.sel}: ${b.props.join(' ')}`);

// wygląd komponentu w aplikacji – naruszenie; układ – wolno
assert.deepEqual(props('.pill { background: red; margin: 4px }'), ['.pill: background']);
assert.deepEqual(props('#ctl button.cmd { padding: 13px 6px; min-height: 40px; font-size: 18px }'), []);
assert.deepEqual(props('button.acc:hover { border-color: #fff }'), ['button.acc:hover: border-color']);
// tylko podmiot selektora: element wewnątrz komponentu to własny element aplikacji
assert.deepEqual(props('.panel .myrow { color: red }'), []);
assert.deepEqual(props('.panel > header .tabs { background: none }'), ['.panel > header .tabs: background']);
// klasa o podobnej nazwie to nie komponent; modyfikator .on sam nie jest komponentem
assert.deepEqual(props('.pill-x, .notes, .item.on { color: red }'), []);
// lista selektorów – tylko te z komponentem
assert.deepEqual(props('.a, .toast.bad { color: red }'), ['.toast.bad: color']);
// @media – do środka; @keyframes – pomijane
assert.deepEqual(props('@media (max-width: 9px) { .topbar { background: #000 } }\n@keyframes x { from { color: red } }'), ['.topbar: background']);
// wyjątek z powodem przed regułą albo w bloku; bez powodu – nie działa
assert.deepEqual(props('/* ui-wyjatek: stan anteny */ .topbar.air { background: red }'), []);
assert.deepEqual(props('.topbar.air { /* ui-wyjatek: stan anteny */ background: red }'), []);
assert.deepEqual(props('/* ui-wyjatek: */ .topbar { background: red }'), ['.topbar: background']);
// wyjątek dotyczy tylko następnej reguły
assert.deepEqual(props('/* ui-wyjatek: x */ .a { color: red }\n.led { background: red }'), ['.led: background']);
// numery wierszy (bloki <style> liczą od swojego początku)
assert.deepEqual(check('\n\n.sec {\n color: red }', 10).map((b) => b.line), [12]);
assert.equal(rules('a{b:c} /* } */ .x{y:z}').length, 2);
console.log('ui-gate: OK');
