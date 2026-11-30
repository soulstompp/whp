<?php
$s = str_repeat('a', 2 ** 26);
preg_match_all('/./', $s, $m); // refused here
echo count($m[0]), "\n";
