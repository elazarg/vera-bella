"""Exercise the receiving office without supplying a simulation or future event queue."""
import unittest

from audit import RELIEF, office


def ledger():
    # Team 1's last release is in flight at relief. Its reply to the roll
    # call arrives after the new officer has already called the waiting boat.
    def slip(team, serial, sent, arrived, poll=False):
        return dict(team=team, serial=serial, sent=sent, arrived=arrived, poll=poll,
                    reader=int(arrived >= RELIEF), accepted=True)

    def boat(beach, t, paper, serial):
        return dict(boat=serial-1, beach=beach,
                    call=dict(load=serial-1, team=0, serial=serial, at=t, paper=paper,
                              officer=int(t >= RELIEF)))

    rows = [slip(0, 0, 0, 0), slip(1, 0, 0, 0),
            slip(0, 1, RELIEF-10, RELIEF+10), slip(0, 1, RELIEF, RELIEF+20, True),
            slip(1, 0, RELIEF, RELIEF+30, True)]
    rows[3]['accepted'] = False
    return dict(mode='recheck', slips=rows,
                boats=[boat(RELIEF-200, RELIEF-200, 0, 1), boat(RELIEF, RELIEF+10, 2, 2)])


class WatchAudit(unittest.TestCase):
    def test_late_duplicate(self):
        r = ledger()
        office(r)
        r['slips'][3]['accepted'] = True
        with self.assertRaisesRegex(ValueError, 'stale'):
            office(r)

    def test_order_without_receipt(self):
        r = ledger()
        r['boats'][1]['call']['at'] -= 1
        with self.assertRaisesRegex(ValueError, 'unauthorized'):
            office(r)

    def test_signature_follows_receipt(self):
        r = ledger()
        r['slips'][2]['reader'] = 0
        with self.assertRaisesRegex(ValueError, 'recipient'):
            office(r)

    def test_no_forced_pause(self):
        r = ledger()
        r['boats'][1]['call']['at'] += 1
        with self.assertRaisesRegex(ValueError, 'missed dispatch'):
            office(r)

    def test_inherited_authority_survives_relief(self):
        r = ledger()
        r['mode'] = 'register'
        r['boats'][1]['call'].update(team=1, serial=1, at=RELIEF, paper=1)
        r['slips'][3]['accepted'] = True
        r['slips'][4]['accepted'] = False
        office(r)
        r['mode'] = 'recheck'
        with self.assertRaisesRegex(ValueError, 'unauthorized'):
            office(r)
