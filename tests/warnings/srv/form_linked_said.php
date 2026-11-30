<?php
echo "before\n";
$s = "\400";
class C extends A { function m(string $x) {} }
class A { function m(int $x) {} }
echo "after\n";
