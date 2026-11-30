<?php
// `exit` under an `@` leaves its level in place: a destructor run at the end reads it.
class D { function __destruct() { echo "dtor er=", error_reporting(), "\n"; $x = $in_dtor; } }
function ex() { $d = new D; exit(0); }
echo "a\n";
$x = @ex();
