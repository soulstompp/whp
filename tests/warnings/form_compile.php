<?php
echo "first\n";
$s = "\777";
echo "second\n";
function never() { return "\400"; }
echo "end\n";
