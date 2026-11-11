<?php
echo "a\n";
$n = "this"; $r = &$$n; // refused here
echo "b\n";
