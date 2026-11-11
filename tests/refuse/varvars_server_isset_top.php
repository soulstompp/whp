<?php
echo "a\n";
$n = '_SERVER';
echo isset($$n) ? 'seen' : 'unseen', "\n"; // refused here
echo "b\n";
