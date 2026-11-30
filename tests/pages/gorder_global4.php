<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, "\n"; } }
function bind() { global $g; }
function set() { global $g; $g = new D('g'); }
bind();
$GLOBALS['z'] = new D('z');
set();
$a = new D('a');
echo "end\n";
