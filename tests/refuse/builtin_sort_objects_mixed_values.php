<?php
class O { public $k; function __construct($k) { $this->k = $k; } }
$a = [new O(10), new O("9a"), new O("2")]; sort($a); // refused here
echo $a[0]->k, "\n";
