<?php
echo "a\n";
$n = 0;
again: // refused here
$n++;
if ($n < 3) goto again;
echo $n, "\n";
