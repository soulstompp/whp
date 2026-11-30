<?php
// take() lets go of its source as soon as it has given its last, so the source's finally runs
// then, not when take()'s generator is freed; a stage freed while suspended lets go of its source
// where PHP frees it.
require_once __DIR__ . '/../../php/whp.php';
use function Whp\{map, filter, take};

function src(string $name) {
    try {
        for ($i = 0; ; $i++) {
            echo "pull $name $i\n";
            yield $i;
        }
    } finally {
        echo "$name fin\n";
    }
}
class Noisy { public function __construct(public string $n) {} public function __destruct() { echo "dtor {$this->n}\n"; } }

foreach (src('a') |> take(2) as $v) {
    echo "got $v\n";
}
echo "after a\n";
$t = src('b') |> take(1);
foreach ($t as $v) {
    echo "got $v\n";
}
echo "loop done b\n";
unset($t);
echo "unset b\n";
$m = src('c') |> map(fn($x) => $x * 2);
foreach ($m as $v) {
    echo "got $v\n";
    if ($v >= 2) {
        break;
    }
}
echo "broke c\n";
unset($m);
echo "unset c\n";
$f = src('d') |> filter(fn($x) => $x > 0) |> map(fn($x) => -$x);
echo $f->current(), "\n";
$f = null;
echo "reassigned d\n";
function inner() {
    $g = src('e') |> map(fn($x) => $x + 1);
    echo "e first ", $g->current(), "\n";
    echo "leaving inner\n";
}
inner();
echo "left inner\n";
foreach ([new Noisy('x'), new Noisy('y')] |> map(fn($o) => $o->n) as $v) {
    echo "got $v\n";
}
echo "after noisy\n";
$keep = (function () { yield new Noisy('p'); yield new Noisy('q'); })() |> take(1);
foreach ($keep as $o) {
    echo "got {$o->n}\n";
}
echo "after take noisy\n";
$alive = src('z') |> map(fn($x) => $x);
$alive->current();
echo "end of page\n";
