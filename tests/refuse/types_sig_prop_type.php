<?php
class A { public int $p = 0; }
class B extends A { public string $p = ""; } // refused here
echo "ran\n";
