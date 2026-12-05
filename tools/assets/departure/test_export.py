import hashlib
import json
from pathlib import Path
import unittest
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
PACKET = ROOT/'assets/art/scenery/transitions/london--london-country/candidates/departure-composition/batch-001'


class RegisteredExportTests(unittest.TestCase):
    def test_hashes_registration_alpha_and_budget(self):
        data=json.loads((PACKET/'study.json').read_text())
        self.assertEqual(hashlib.sha256((ROOT/data['master']).read_bytes()).hexdigest(),data['master_sha256'])
        decoded=0
        for layer in data['layers']:
            path=ROOT/layer['path']
            self.assertEqual(hashlib.sha256(path.read_bytes()).hexdigest(),layer['sha256'])
            with Image.open(path) as image:
                self.assertEqual(image.mode,'RGBA')
                self.assertEqual(image.size,(layer['width']+2,layer['height']))
                self.assertEqual(image.getpixel((500,0))[3],0)
                self.assertEqual(image.getpixel((500,1099))[3],255)
                decoded+=image.width*image.height*4
        self.assertLessEqual(decoded,128*1024*1024)

    def test_every_neighbour_guard_is_pixel_identical(self):
        for plane in ['far','middle']:
            for index in range(5):
                with Image.open(PACKET/'exports'/f'{plane}-{index:02}.png') as a, Image.open(PACKET/'exports'/f'{plane}-{index+1:02}.png') as b:
                    for column in [0,1]:
                        self.assertEqual([a.getpixel((2000+column,y)) for y in range(1100)],
                                         [b.getpixel((column,y)) for y in range(1100)])


if __name__=='__main__':
    unittest.main()
