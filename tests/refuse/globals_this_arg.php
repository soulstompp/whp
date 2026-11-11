<?php
echo "a\n";
function g(&$x) {} g($GLOBALS["this"]); // refused here
echo "b\n";
