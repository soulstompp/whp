<?php
echo "a\n";
$n = "this"; $$n[0] = 1; // refused here
echo "b\n";
