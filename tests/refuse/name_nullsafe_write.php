<?php
echo "a\n";
$o = null;
$o?->b = 1; // refused here
echo "b\n";
