<?php
// A throw no frame catches leaves every `@` it passed: the level comes back before the end.
class D { function __destruct() { echo "dtor er=", error_reporting(), "\n"; $x = $in_dtor; } }
function th() { throw new Exception("x"); }
$d = new D;
echo "a\n";
$x = @th();
