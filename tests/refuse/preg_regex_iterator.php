<?php
echo json_encode(preg_grep('/a/', ['apple', 'pear', 'kiwi'])), "\n";
$it = new RegexIterator(new ArrayIterator(['apple', 'pear', 'kiwi']), '/a/'); // refused here
foreach ($it as $k => $v) {
    echo "$k $v\n";
}
