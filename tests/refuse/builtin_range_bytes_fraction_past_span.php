<?php
try {
    var_dump(range("a", "b", 1.5)); // refused here
} catch (ValueError $e) { echo $e->getMessage(), "\n"; }
