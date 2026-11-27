<?php
class P {} class Q extends P {} class A { function m(): Q { return new Q; } }
class B extends A { function m(): P { return new P; } } // refused here
echo "ran\n";
