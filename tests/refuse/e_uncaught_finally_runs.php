<?php
function f() { try { throw new Exception("escapes"); } finally { echo "finally ran\n"; } } // refused here
f();
