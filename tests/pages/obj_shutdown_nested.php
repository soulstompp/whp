<?php
class D { function __construct(public $n, public $kid = null) {} function __destruct() { echo "~", $this->n, "\n"; } }
$outer = new D('outer', new D('inner', new D('innermost')));
$list = [new D('list0', new D('list0kid')), new D('list1')];
$obj = new stdClass; $obj->a = new D('prop-a'); $obj->b = new D('prop-b');
echo "end of script\n";
