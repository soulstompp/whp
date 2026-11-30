<?php
// A page that ends in an uncaught throwable whose message HTML escapes.
echo "before\n";
throw new Exception("a <b> & \"q\" 'r'");
