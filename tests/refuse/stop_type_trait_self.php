<?php
echo "before\n";
trait T {
    function f(): self&Countable { return $this; }
}
