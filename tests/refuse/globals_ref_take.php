<?php
echo "a\n";
$r = &$GLOBALS; // refused here
echo "b\n";
