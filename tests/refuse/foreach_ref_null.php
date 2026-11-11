<?php
echo "a\n";
foreach ($nope as &$v) {} // refused here
echo "b\n";
