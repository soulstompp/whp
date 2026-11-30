<?php
echo json_encode(preg_replace('/a/', 'x', ['a', 'b'])), "\n";
echo json_encode(preg_replace('/a/', 'x', ['a', ['b']])), "\n"; // refused here
