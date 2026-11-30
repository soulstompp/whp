<?php
class A { function m(Foo $x) {} }
class B extends A { function m(Bar $x) {} }
echo "ran\n";
