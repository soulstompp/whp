<?php
class A { public static int $p = 0; }
class B extends A { public static string $p = ""; } // refused here
echo "ran\n";
