<?php
class A { function m(Foo $x) {} }
class B extends A { function m(Bar $x) {} } // refused here
echo "ran\n";
