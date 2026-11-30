<?php
class D { function __construct(public $n) {} function __destruct() { echo "dtor {$this->n} "; } }
$a = new D('a'); $b = new D('b'); $c = [new D('c1'), new D('c2')]; $d = new D('d');
echo "end\n";
