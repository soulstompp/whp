<?php
class Changes implements JsonSerializable {
    public function jsonSerialize(): mixed {
        $GLOBALS['seen']->count = 2;
        return 'changed';
    }
}
$seen = new stdClass;
$seen->count = 1;
echo json_encode([$seen, new Stdclass]), "\n";
echo json_encode([$seen, new Changes]), "\n"; // refused here
