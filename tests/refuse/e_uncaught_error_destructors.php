<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, "\n"; } }
function f() { $local = new D('local'); undefined_fn(); }
$g = new D('global');
f();
