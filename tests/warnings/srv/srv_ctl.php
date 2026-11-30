<?php
echo "a\n";
ini_set('display_errors', 'stderr');
$x = $u1;
ini_set('display_errors', '1');
ini_set('html_errors', '0');
$x = $u2;
ini_set('html_errors', '1');
$x = $u3;
echo "end\n";
