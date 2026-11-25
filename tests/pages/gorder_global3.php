<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, "\n"; } }
function mkh() { global $h; $h = new D('h'); }
function mkg() { global $g; $g = new D('g'); }
$a = new D('a');
mkh();
$GLOBALS['z'] = new D('z');
mkg();
$b = new D('b');
echo "end\n";
