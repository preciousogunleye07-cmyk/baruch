import { describe, expect, it } from "vitest"
import { readStepping } from "@/lib/reference-stepper"
import type { Book } from "@/types"

const book = (book_number: number, name: string, abbreviation: string, testament: "OT" | "NT"): Book => ({
  id: book_number, translation_id: 1, book_number, name, abbreviation, testament,
})
const books = [
  book(18, "Job", "Job", "OT"), book(39, "Malachi", "Mal", "OT"), book(40, "Matthew", "Matt", "NT"),
  book(41, "Mark", "Mark", "NT"), book(43, "John", "John", "NT"), book(62, "I John", "1John", "NT"),
]

describe("readStepping", () => {
  it("prefers the New Testament", () => {
    expect(readStepping("ma", books)?.book.name).toBe("Matthew")
    expect(readStepping("jo", books)?.book.name).toBe("John")
    expect(readStepping("ma", books, 2)?.book.name).toBe("Malachi")
  })
  it("keeps a typed chapter and verse", () => {
    expect(readStepping("matt 5", books)).toMatchObject({ chapter: 5, verse: 1 })
    expect(readStepping("Matthew 5:9", books)).toMatchObject({ chapter: 5, verse: 9 })
    expect(readStepping("1 jo 2:3", books)).toMatchObject({ chapter: 2, verse: 3, book: { name: "I John" } })
  })
  it("leaves words alone", () => {
    expect(readStepping("god so loved", books)).toBeNull()
    expect(readStepping("m", books)).toBeNull()
  })
})
