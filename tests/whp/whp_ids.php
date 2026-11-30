<?php
// The Whp\ functions make the twin's objects at the twin's moments, so an object the page makes
// after them takes the id PHP gives it: map() one Closure, applying it one Generator, its walk
// over an object one more.
require_once __DIR__ . '/../../php/whp.php';
use function Whp\{map, filter, take, array_map, array_filter};

function id(string $label): void { $o = new stdClass; echo $label, ' #', spl_object_id($o), "\n"; }
function gen() { yield 1; yield 2; yield 3; }
id('start');
$m = map(fn($x) => $x + 1);
id('after map');
$g = [1, 2] |> $m;
id('after apply');
foreach ($g as $v) { id("in loop $v"); }
id('after loop');
unset($g);
id('after unset g');
unset($m);
id('after unset m');
$h = gen() |> filter(fn($x) => $x > 1);
id('after filter of a generator');
foreach ($h as $v) { id("filter loop $v"); }
id('after filter loop');
$h = null;
id('after h null');
$o = array_map(fn($x) => $x * 2, gen());
id('after old map of a generator');
foreach ($o as $v) { id("old loop $v"); }
$o = array_filter(gen());
id('after old filter of a generator');
$o = array_map(fn($x) => $x, [1]);
id('after old map of an array');
$c = gen() |> map('abs') |> take(2) |> map('strval');
id('after three stages');
foreach ($c as $v) { id("three loop $v"); }
unset($c, $o);
id('end');
var_dump(new stdClass);
