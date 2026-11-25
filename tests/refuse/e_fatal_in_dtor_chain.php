<?php
class A { function __destruct() { echo "A dtor\n"; undefined_call(); } }
class B { function __destruct() { echo "B dtor\n"; } }
$b = new B;
$a = new A;
echo "end\n";
