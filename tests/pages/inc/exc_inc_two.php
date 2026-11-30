<?php
function g($a) { throw new Exception("deep"); }
g([1, 2]);
