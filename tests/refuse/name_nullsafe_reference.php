<?php
echo "a\n";
$o = null;
$r = &$o?->b; // refused here
echo "b\n";
