<?php
echo preg_replace('/a/i', 'b', 'A'), "\n";
var_dump(preg_replace('/a/e', 'b', 'a')); // refused here
