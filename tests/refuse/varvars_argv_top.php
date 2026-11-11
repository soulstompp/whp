<?php
echo "a\n";
$n = 'argv';
echo gettype($$n), "\n"; // refused here
echo "b\n";
