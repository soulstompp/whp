<?php
echo "a\n";
$GLOBALS["this"] .= "x"; // refused here
echo "b\n";
