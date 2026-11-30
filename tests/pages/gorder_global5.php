<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, "\n"; } }
function mk() { global $g; $g = new D('g'); }
mk();
$GLOBALS['z'] = new D('z');
$g = new D('g2');
echo "end\n";
