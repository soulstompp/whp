<?php
// A string written past the int range that reads as a small float: PHP puts it beyond every int.
$a = ["5", "100000000000000000000e-20", "3.0", "2"]; sort($a); echo implode("|", $a), "\n"; // refused here
