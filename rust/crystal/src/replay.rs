use super::*;
impl Bot {
    fn json(&self) -> Value {
        let b = self.body;
        json!({"x":b.p.x,"y":b.p.y,"angle":b.angle,"v":b.pace,"side":b.side,"load":self.load.is_some() as u8,
 "loadColor":self.load.map(|k|COLORS[k]),"hasGemstone":self.stone,"action":self.action,"intent":LABELS[self.act as usize],
 "reason":LABELS[self.act as usize],"points":self.points,"auto":self.auto,"collected":self.collected,"scored":self.scored,
 "missed":self.missed,"passed":self.passed,"stolen":self.stolen,"fouls":self.fouls,"docked":b.docked,"gemstone":self.scored_stone,
 "caveL2":self.cave[1],"caveL1":self.cave[0],"classifier":self.classifier})
    }
}
impl Match for State<'_> {
    fn decisions(&self, slot: usize) -> &[u32] {
        &self.decisions[slot]
    }
    fn step(&mut self, tick: usize) {
        self.tick(tick)
    }
    fn observation(&self) -> [Observation; 6] {
        self.bots.map(|b| Observation {
            p: b.p(),
            radius: b.body.r,
            docked: b.body.docked,
            defending: b.action.starts_with("Defend") || b.action.starts_with("Guard"),
            progress: ((b.collected + b.scored + b.passed) as u64) * 8
                + 4 * b.stone as u64
                + 2 * b.load.is_some() as u64
                + b.body.docked as u64,
        })
    }
    fn score(&self) -> [i32; 2] {
        self.sides.map(|s| s.score)
    }
    fn frame(&self) -> Value {
        let t = self.t;
        let pieces = self
            .floor
            .iter()
            .map(|p| json!([p.p.x, p.p.y, COLORS[p.color], p.id]))
            .collect::<Vec<_>>();
        let flight = self
            .air
            .iter()
            .map(|f| {
                let p = f.piece;
                let q = p.p + (f.aim - p.p) * ((t - f.start) / (f.land - f.start)).clamp(0., 1.);
                json!([q.x, q.y, COLORS[p.color], p.id])
            })
            .collect::<Vec<_>>();
        let poles = self.sides.map(|s| {
            (0..12)
                .map(
                    |k| json!({"count":s.poles[k],"matched":s.matched[k],"color":COLORS[COLOR[k]]}),
                )
                .collect::<Vec<_>>()
        });
        json!({"t":t,"score":self.score(),"phase":([15.,18.,138.,153.].partition_point(|&end|end<=t)),
 "supply":self.sides.map(|s|s.stock.iter().sum::<i32>()),"classifier":self.sides.map(|s|s.class),
 "gemstoneWinner":self.winner.map_or(-1,|w|w as i32),"gemstonePos":self.sides.map(|s|s.gem),
 "gemstoneState":self.sides.map(|s|s.stone),"poles":poles,"pieces":pieces,"flight":flight,
 "scored":self.sides.map(|s|s.c),"out":self.out,"bots":self.bots.each_ref().map(Bot::json)})
    }
    fn finish(&self) -> Value {
        let results=[0,1].map(|i|{
 let s=self.sides[i];
 let sort=(0..4).map(|c|(0..12).filter(|&k|COLOR[k]==c&&s.matched[k]>=4).count()).min().unwrap().min(2);
 let movement=(s.leave+s.climbed*20>=26)as usize;let win=(s.score>self.sides[1-i].score)as usize;
 let rp=sort+movement+win;
 json!({"total":s.score,"leave":s.leave,"autoCrystals":s.auto,"teleopCrystals":s.tele,"climb":s.climbed*20,"gemstone":30*s.c.gemstone,"credit":s.credit,
 "crystals":s.c,"classifierCount":s.class,"gemstoneWinner":self.winner==Some(i),"gemstoneScored":s.c.gemstone>0,"climbed":s.climbed,
 "passes":team(i).map(|k|self.bots[k].passed).sum::<u32>(),"stolen":team(i).map(|k|self.bots[k].stolen).sum::<u32>(),
 "colorSort":sort,"coopertition":0,"movement":movement,"winRp":win,"qualRp":rp,"bonus":[sort>0,movement>0],"rp":rp})
 });
        let mine = self.sides.map(|s| s.stock.iter().sum::<i32>());
        let chute = [0, 1].map(|s| self.chute.iter().filter(|c| c.1 == s).count());
        let held = self.bots.iter().filter(|b| b.load.is_some()).count();
        let cave = self.sides.iter().flat_map(|s| s.poles).sum::<i32>();
        let total = mine.iter().sum::<i32>()
            + cave
            + self.out
            + (held + self.floor.len() + self.air.len() + self.chute.len()) as i32;
        let bonus = results
            .each_ref()
            .map(|s| s["bonus"][0] == true || s["bonus"][1] == true);
        json!({"score":self.score(),"results":results,"events":self.events,"bots":self.bots.each_ref().map(Bot::json),"bonus":bonus,
 "paths":self.schedule,
 "inventory":{"mine":mine,"chute":chute,"floor":self.floor.len(),"air":self.air.len(),"held":held,"cave":cave,"out":self.out,"total":total,"gemstones":2}})
    }
}
