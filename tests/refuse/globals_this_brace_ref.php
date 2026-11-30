<?php
echo "a\n";
$r = &${"this"}; // refused here
echo "b\n";
