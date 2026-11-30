<?php require __DIR__ . '/plugin.php';
// A plugin's parameters as PHP declares a built-in's: a variadic one of a union type, a union
// taking each of its members in the page's mode, a default written as the class's constant, and
// an object of a plugin's class whose state the call reads.
use WhpTest\Holder;
use WhpTest\Counter;
function show(Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
class Mine extends Counter {
}
$h = new Holder();
var_dump($h->sum(), $h->sum(1), $h->sum(1, 2, 3), $h->sum(1, 2.5), $h->sum('4', 5), $h->sum(...[1, 2]));
var_dump($h->label('ab'), $h->label(7), $h->label('abcdef'), $h->label('a', 5), $h->label(2.0), $h->label(true));
var_dump(Holder::PAD, $h->label(x: 'n', width: 1));
try { $h->label([]); } catch (TypeError $e) { show($e); }
try { $h->label(); } catch (ArgumentCountError $e) { show($e); }
$c = new Counter(5);
$c->add(2);
var_dump($h->take($c));
var_dump($h->take(new Mine(9)));
try { $h->take(new stdClass()); } catch (TypeError $e) { show($e); }
try { $h->take(null); } catch (TypeError $e) { show($e); }
var_dump($c->value());
