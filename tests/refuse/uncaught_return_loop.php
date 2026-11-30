<?php
// A `return` inside a try statement inside a loop lets go of what the loop holds while the page
// still runs: the destructor's frame is at the return, and what it throws passes the try
// statement.
class bar {
    public $y;
    function __destruct() {
        throw new Exception("d");
    }
}
foreach (new bar as $y) {
    try {
        return new Exception;
    } catch (Exception $e) {
        echo "not here\n";
    }
}
