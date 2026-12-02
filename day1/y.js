import { readFile } from 'node:fs/promises';

const loadFile = async () => {
  const text = await readFile('./input.txt', 'utf-8')
  return text
}

const text = await loadFile()

const work = () => {
  // let arry = []
  // for (let i = 0; i < text.length; i++) {
  //   arry.push(text[i])
  // }
  const arry = text.trimEnd().split(/\r?\n/)

  const dict = new Map

  for (const num of arry) {
    dict.set(num, (dict.get(num) ?? 0) + 1)
  }

  let sorted = [...dict.entries()].sort((a, b) => a[1] - b[1])

  let max = sorted.splice(0, 3)
  let les = sorted.splice(-3)

  console.log('max', max)
  console.log('les', les)


  // console.log(sorted)

  // let mostc = [10000000, 10000000, 1000000000000]
  // let mostcnume = []
  //
  // for (const [num, count] of dict) {
  //   if (count < mostc[0]) {
  //     mostc[2] = mostc[1]
  //     mostcnume[2] = mostcnume[1]
  //     mostc[1] = mostc[0]
  //     mostcnume[1] = mostcnume[0]
  //
  //     mostc[0] = count
  //     mostcnume[0] = num
  //
  //   } else if (count < mostc[1]) {
  //     mostc[2] = mostc[1]
  //     mostcnume[2] = mostcnume[1]
  //
  //     mostc[1] = count
  //     mostcnume[1] = num
  //   } else if (count < mostc[2]) {
  //     mostc[2] = count
  //     mostcnume[2] = num
  //   }
  // }
  // console.log(mostc)
  // console.log(mostcnume)
}

work()








