<?php
echo "a\n";
$o = new stdClass;
var_dump(current($o)); // refused here
echo "b\n";
