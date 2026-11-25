<?php
echo "a\n";
function g(&$x) {} g($GLOBALS["this"]);
echo "b\n";
