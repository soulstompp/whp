<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, "\n"; } }
function mk() { $GLOBALS['z'] = new D('z-made-in-fn'); }
$a = new D('a');
mk();
$b = new D('b');
echo "end\n";
