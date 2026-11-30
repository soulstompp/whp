<?php
$z = [1]; $z["me"] = &$z;
var_dump(count(array_merge_recursive(["me" => [0]], $z))); // refused here
