<?php
class D { function __construct(public $n) {} function __destruct() { echo "~", $this->n, "\n"; } }
$arr = [new D('arr0'), new D('arr1')];
$shared = new D('shared');
$also = $shared;
$cyc = new stdClass; $cyc->me = $cyc; $cyc->d = new D('in-cycle');
$last = new D('last');
echo "end of script\n";
