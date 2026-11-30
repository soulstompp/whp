<?php
echo "before\n";
if (true) { class A { function m(int $x) {} } }
class B extends A { function m(string $x) {} } // refused here
echo "ran\n";
