<?php
echo "a\n";
$r = &$GLOBALS["this"]; // refused here
echo "b\n";
