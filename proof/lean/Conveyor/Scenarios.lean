import Conveyor.Contract
import Conveyor.Domain.Board

namespace Conveyor.Scenarios
open Conveyor.Contract

def svc_10_1 : Scenario :=
  { verify := "svc-10.1"
    action := "cards.create"
    given := [{ kind := "precondition", name := "authorised_seat", args := [("role", "seat"), ("scope", "board"), ("tenancy", "tenant")] }]
    thenClauses := [{ kind := "clause", name := "row_count", args := [("count", "1"), ("entity", "card")] }, { kind := "clause", name := "event_count", args := [("count", "1"), ("event", "creation")] }] }

def svc_10_1_wellFormed : Prop := Scenario.WellFormed svc_10_1

def svc_10_2 : Scenario :=
  { verify := "svc-10.2"
    action := "cards.move"
    given := [{ kind := "precondition", name := "card_unmovable", args := [("target", "requested")] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("status", "409")] }, { kind := "clause", name := "row_unchanged", args := [("entity", "card")] }] }

def svc_10_2_wellFormed : Prop := Scenario.WellFormed svc_10_2

def svc_10_2_boardAcceptance : Conveyor.Domain.Board.Acceptance :=
  { requiresUnmovable := true
    refusedStatus := 409
    rowUnchanged := true }

def svc_10_2_semantics (decide : Conveyor.Domain.Board.Facts → Conveyor.Domain.Board.Decision) : Prop :=
  Conveyor.Domain.Board.Acceptance.HoldsWith decide svc_10_2_boardAcceptance

def svc_10_3 : Scenario :=
  { verify := "svc-10.3"
    action := "cards.spec_put"
    given := [{ kind := "precondition", name := "spec_missing_shape", args := [] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("status", "422")] }, { kind := "clause", name := "row_unchanged", args := [("entity", "spec")] }] }

def svc_10_3_wellFormed : Prop := Scenario.WellFormed svc_10_3

def svc_10_4 : Scenario :=
  { verify := "svc-10.4"
    action := "cards.move"
    given := [{ kind := "precondition", name := "completion_requires_proof", args := [("entity", "card")] }]
    thenClauses := [{ kind := "clause", name := "refused", args := [("status", "409")] }, { kind := "clause", name := "not_marked_done", args := [("entity", "card")] }] }

def svc_10_4_wellFormed : Prop := Scenario.WellFormed svc_10_4
end Conveyor.Scenarios
