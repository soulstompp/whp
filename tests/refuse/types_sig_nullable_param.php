<?php
class A { function m(?int $x) {} }
class B extends A { function m(int $x) {} }
echo "ran\n";
