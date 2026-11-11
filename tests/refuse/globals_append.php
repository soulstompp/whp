<?php
echo "a\n";
$GLOBALS[] = 1; // refused here
echo "b\n";
