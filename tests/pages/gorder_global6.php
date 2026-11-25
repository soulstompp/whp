<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, "\n"; } }
function bind() { global $b; }
$a = new D('a');
$b = new D('b');
$c = new D('c');
bind();
echo "end\n";
