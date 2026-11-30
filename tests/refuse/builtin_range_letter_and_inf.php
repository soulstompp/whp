<?php
try {
    var_dump(range("a", INF)); // refused here
} catch (ValueError $e) { echo $e->getMessage(), "\n"; }
