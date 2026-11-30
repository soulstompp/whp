<?php
echo "before\n";
class C { function __call($n, $a) { echo "call\n"; } }
$c = new C;
$c->{"a"}();
$c->{1 + 1}();
