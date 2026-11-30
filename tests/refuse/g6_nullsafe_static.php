<?php
echo "x\n";
var_dump(null?->bar());
var_dump(null?->bar()::$baz); // refused here
