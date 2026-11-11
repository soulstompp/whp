<?php
echo "a\n";
$$undef = 5; // refused here
var_dump(${""});
echo "b\n";
