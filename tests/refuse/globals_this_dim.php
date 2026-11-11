<?php
echo "a\n";
$GLOBALS["this"][0] = 1; // refused here
echo "b\n";
