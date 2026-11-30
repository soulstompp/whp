<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, "\n"; } }
$first = new D('first-held-twice');
$second = new D('second');
$alias = $first;
$arr = [new D('arr0'), new D('arr1')];
$third = new D('third');
echo "end of script\n";
