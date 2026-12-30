export const crystalField={
 "width": 16.512,
 "height": 8.211,
 "wing": 4.126,
 "start": 4.126,
 "midline": 8.256,
 "cave": {
  "x": 4.128,
  "y": 4.106,
  "r": 1.171,
  "upperR": 0.621,
  "zoneHalf": 1.443,
  "gemstone": {
   "x": 4.165,
   "y": 4.106
  }
 },
 "classifier": {
  "x": 0,
  "y": 2.664,
  "width": 1.575,
  "zoneDepth": 0.22,
  "zoneHalf": 0.82
 },
 "mine": {
  "x": 15.292,
  "y": 7.28,
  "solid": {
   "x": 16.062,
   "y": 7.8,
   "r": 0.55
  },
  "zoneXMin": 14.655000000000001,
  "zoneY": 6.993
 },
 "jewelry": {
  "x": 8.256,
  "y": 4.1055,
  "r": 0.293
 },
 "caveExit": {
  "xMin": 1.351,
  "xMax": 5.129,
  "yMax": 1.463,
  "posts": [
   {
    "x": 1.568,
    "y": 1.26,
    "r": 0.16
   },
   {
    "x": 4.93,
    "y": 1.26,
    "r": 0.16
   }
  ],
  "rungs": [
   {
    "climb": {
     "x": 2.15,
     "y": 0.78
    },
    "approach": {
     "x": 2.15,
     "y": 1.9
    }
   },
   {
    "climb": {
     "x": 3.25,
     "y": 0.78
    },
    "approach": {
     "x": 3.25,
     "y": 1.9
    }
   },
   {
    "climb": {
     "x": 4.35,
     "y": 0.78
    },
    "approach": {
     "x": 4.35,
     "y": 1.9
    }
   }
  ]
 },
 "poles": [
  {
   "id": 0,
   "level": 2,
   "color": "orange",
   "x": 4.347,
   "y": 3.887
  },
  {
   "id": 1,
   "level": 2,
   "color": "purple",
   "x": 3.909,
   "y": 3.887
  },
  {
   "id": 2,
   "level": 2,
   "color": "yellow",
   "x": 4.347,
   "y": 4.324
  },
  {
   "id": 3,
   "level": 2,
   "color": "green",
   "x": 3.909,
   "y": 4.324
  },
  {
   "id": 4,
   "level": 1,
   "color": "orange",
   "x": 4.891,
   "y": 4.422
  },
  {
   "id": 5,
   "level": 1,
   "color": "purple",
   "x": 4.891,
   "y": 3.79
  },
  {
   "id": 6,
   "level": 1,
   "color": "yellow",
   "x": 4.444,
   "y": 3.343
  },
  {
   "id": 7,
   "level": 1,
   "color": "green",
   "x": 3.812,
   "y": 3.343
  },
  {
   "id": 8,
   "level": 1,
   "color": "yellow",
   "x": 3.812,
   "y": 4.868
  },
  {
   "id": 9,
   "level": 1,
   "color": "green",
   "x": 4.444,
   "y": 4.868
  },
  {
   "id": 10,
   "level": 1,
   "color": "purple",
   "x": 3.365,
   "y": 4.422
  },
  {
   "id": 11,
   "level": 1,
   "color": "orange",
   "x": 3.365,
   "y": 3.79
  }
 ],
 "wingCrystals": [
  {
   "x": 1.588,
   "y": 2.065,
   "color": "purple"
  },
  {
   "x": 1.588,
   "y": 3.669,
   "color": "green"
  },
  {
   "x": 1.588,
   "y": 5.273,
   "color": "orange"
  },
  {
   "x": 1.588,
   "y": 6.877,
   "color": "yellow"
  }
 ],
 "midCrystals": [
  {
   "x": 8.256,
   "y": 0.677,
   "color": "yellow"
  },
  {
   "x": 8.256,
   "y": 1.566,
   "color": "green"
  },
  {
   "x": 8.256,
   "y": 2.455,
   "color": "orange"
  },
  {
   "x": 8.256,
   "y": 3.344,
   "color": "purple"
  },
  {
   "x": 8.256,
   "y": 4.868,
   "color": "purple"
  },
  {
   "x": 8.256,
   "y": 5.757,
   "color": "orange"
  },
  {
   "x": 8.256,
   "y": 6.646,
   "color": "green"
  },
  {
   "x": 8.256,
   "y": 7.535,
   "color": "yellow"
  }
 ]
}
export const crystalChoices={
 "tier": [
  "Elite",
  "Strong",
  "Third"
 ],
 "role": [
  "Balanced",
  "Cave cycler",
  "Classifier",
  "Feeder",
  "Defense",
  "Gemstone"
 ],
 "autoPlan": [
  "Adaptive",
  "Wing clear",
  "Midline rush",
  "Preload only"
 ],
 "preloadColor": [
  "auto",
  "orange",
  "yellow",
  "green",
  "purple"
 ],
 "endgame": [
  "Climb",
  "Gemstone",
  "Defend jewelry",
  "None"
 ]
}
export const crystalActions=[
 "Collect mine",
 "Collect wing",
 "Collect midline",
 "Steal crystal",
 "Cave L2",
 "Cave L1",
 "Classifier",
 "Ferry",
 "Defend scorer",
 "Defend mine",
 "Score gemstone",
 "Defend jewelry",
 "Climb"
]
export const starts=[
 {
  "x": 4.126,
  "y": 2.05
 },
 {
  "x": 4.126,
  "y": 5.95
 },
 {
  "x": 4.126,
  "y": 7.25
 },
 {
  "x": 12.386,
  "y": 2.05
 },
 {
  "x": 12.386,
  "y": 5.95
 },
 {
  "x": 12.386,
  "y": 7.25
 }
]
export const poles=[
 [
  {
   "id": 0,
   "level": 2,
   "color": "orange",
   "x": 4.347,
   "y": 3.887
  },
  {
   "id": 1,
   "level": 2,
   "color": "purple",
   "x": 3.909,
   "y": 3.887
  },
  {
   "id": 2,
   "level": 2,
   "color": "yellow",
   "x": 4.347,
   "y": 4.324
  },
  {
   "id": 3,
   "level": 2,
   "color": "green",
   "x": 3.909,
   "y": 4.324
  },
  {
   "id": 4,
   "level": 1,
   "color": "orange",
   "x": 4.891,
   "y": 4.422
  },
  {
   "id": 5,
   "level": 1,
   "color": "purple",
   "x": 4.891,
   "y": 3.79
  },
  {
   "id": 6,
   "level": 1,
   "color": "yellow",
   "x": 4.444,
   "y": 3.343
  },
  {
   "id": 7,
   "level": 1,
   "color": "green",
   "x": 3.812,
   "y": 3.343
  },
  {
   "id": 8,
   "level": 1,
   "color": "yellow",
   "x": 3.812,
   "y": 4.868
  },
  {
   "id": 9,
   "level": 1,
   "color": "green",
   "x": 4.444,
   "y": 4.868
  },
  {
   "id": 10,
   "level": 1,
   "color": "purple",
   "x": 3.365,
   "y": 4.422
  },
  {
   "id": 11,
   "level": 1,
   "color": "orange",
   "x": 3.365,
   "y": 3.79
  }
 ],
 [
  {
   "id": 0,
   "level": 2,
   "color": "orange",
   "x": 4.347,
   "y": 4.324
  },
  {
   "id": 1,
   "level": 2,
   "color": "purple",
   "x": 3.909,
   "y": 4.324
  },
  {
   "id": 2,
   "level": 2,
   "color": "yellow",
   "x": 4.347,
   "y": 3.8870000000000005
  },
  {
   "id": 3,
   "level": 2,
   "color": "green",
   "x": 3.909,
   "y": 3.8870000000000005
  },
  {
   "id": 4,
   "level": 1,
   "color": "orange",
   "x": 4.891,
   "y": 3.7890000000000006
  },
  {
   "id": 5,
   "level": 1,
   "color": "purple",
   "x": 4.891,
   "y": 4.421
  },
  {
   "id": 6,
   "level": 1,
   "color": "yellow",
   "x": 4.444,
   "y": 4.868
  },
  {
   "id": 7,
   "level": 1,
   "color": "green",
   "x": 3.812,
   "y": 4.868
  },
  {
   "id": 8,
   "level": 1,
   "color": "yellow",
   "x": 3.812,
   "y": 3.343
  },
  {
   "id": 9,
   "level": 1,
   "color": "green",
   "x": 4.444,
   "y": 3.343
  },
  {
   "id": 10,
   "level": 1,
   "color": "purple",
   "x": 3.365,
   "y": 3.7890000000000006
  },
  {
   "id": 11,
   "level": 1,
   "color": "orange",
   "x": 3.365,
   "y": 4.421
  }
 ]
]
export const crystalStart=i=>starts[i]
export const crystalPoles=side=>poles[side]
export const toWorld=(p,side)=>({x:side?crystalField.width-p.x:p.x,y:p.y})
