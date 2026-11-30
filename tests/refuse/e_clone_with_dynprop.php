<?php
class Cl { public $a = 1; }
$v = clone(new Cl, ['nope' => 1]);
var_dump($v);
