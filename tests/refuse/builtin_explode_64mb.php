<?php
$s = str_repeat(',', 2 ** 26);
echo count(explode(',', $s)), "\n";
