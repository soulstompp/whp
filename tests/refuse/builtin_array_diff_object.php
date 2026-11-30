<?php
try {
    var_dump(array_diff([1], [new stdClass])); // refused here
} catch (Error $e) { echo $e->getMessage(), "\n"; }
