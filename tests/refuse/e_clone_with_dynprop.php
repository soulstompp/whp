<?php
class Cl { public $a = 1; }
$v = clone(new Cl, ['nope' => 1]); // refused here
var_dump($v);
