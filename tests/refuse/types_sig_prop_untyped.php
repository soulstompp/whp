<?php
class A { public int $p = 0; }
class B extends A { public $p = 0; } // refused here
echo "ran\n";
