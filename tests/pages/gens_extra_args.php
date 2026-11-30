<?php
// What a generator was given past its parameters it holds until it goes, let go after its
// variables, and a collection looks through it.
class D { function __construct(public $n) {} function __destruct() { echo "{$this->n} gone\n"; } }
function g($a) { $b = new D('b'); yield 1; }
$x = g(new D('a'), new D('extra1'), new D('extra2')); unset($x); echo "-- not begun\n";
$x = g(new D('a'), new D('extra1'), new D('extra2')); $x->current(); unset($x); echo "-- begun\n";
function h() { yield 1; }
$o = new stdClass; $o->g = h($o); unset($o); echo "not begun: ", gc_collect_cycles(), "\n";
$o = new stdClass; $o->g = h($o); $o->g->current(); unset($o); echo "begun: ", gc_collect_cycles(), "\n";
foreach (h(new D('in foreach')) as $v) { echo "$v\n"; }
echo "end\n";
