<?php
class Late { function __destruct() { echo "~late\n"; } }
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, "\n"; if ($this->n === 'a') { $GLOBALS['late'] = new Late; echo "made late\n"; } } }
$a = new D('a');
$b = new D('b');
echo "end of script\n";
