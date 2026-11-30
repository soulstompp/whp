<?php
$s = str_repeat('a', 2 ** 26);
echo count(preg_split('//', $s)), "\n";
