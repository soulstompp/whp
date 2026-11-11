<?php
// Strings written past the int range that read as one float: PHP orders them as text.
$a = ["9223372036854775809", "9223372036854775808", "+9223372036854775808", " 9223372036854775808"]; sort($a); echo implode("|", $a), "\n"; // refused here
