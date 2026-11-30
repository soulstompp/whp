<?php
echo "a\n";
var_dump(array_key_exists(null, ["" => 1])); // refused here
echo "b\n";
