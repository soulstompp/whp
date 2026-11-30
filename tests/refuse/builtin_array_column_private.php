<?php
class P { public $a = 1; private $c = 3; static function in() { return array_column([new P], "c"); } }
var_dump(P::in()); // refused at line 2
