"use client"

import { useMziziHarness } from "@/lib/harness"

import * as React from "react"
import { Avatar, AvatarFallback } from "@/components/ui/avatar"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardFooter, CardHeader, CardTitle } from "@/components/ui/card"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import { ArrowLeft, ArrowRight, Check, Sparkles, Upload } from "@/lib/icons"

const interests = [
  { label: "Farming", color: "bg-status-success-container text-status-success-on-container border-status-success/30" },
  { label: "Mining", color: "bg-status-danger-container text-status-danger-on-container border-status-danger/30" },
  { label: "Travel", color: "bg-status-info-container text-status-info-on-container border-status-info/30" },
  { label: "Tourism", color: "bg-status-premium-container text-status-premium-on-container border-status-premium/30" },
  { label: "Sports", color: "bg-status-warning-container text-status-warning-on-container border-status-warning/30" },
  { label: "Technology", color: "bg-status-info-container text-status-info-on-container border-status-info/30" },
  { label: "Music", color: "bg-status-premium-container text-status-premium-on-container border-status-premium/30" },
  { label: "Food", color: "bg-status-success-container text-status-success-on-container border-status-success/30" },
  { label: "Business", color: "bg-status-danger-container text-status-danger-on-container border-status-danger/30" },
  { label: "Education", color: "bg-status-warning-container text-status-warning-on-container border-status-warning/30" },
]

const steps = ["Welcome", "Profile", "Interests", "Complete"]

function OnboardingFlow() {
  const { motion } = useMziziHarness("onboarding-flow")
  const animStyle = React.useMemo(
    () =>
      motion.prefersReduced
        ? {}
        : {
            animation: `nyuchi-fade-slide-up ${motion.enterDuration}ms ${motion.enterEasing} both`,
          },
    [motion]
  )
  const [step, setStep] = React.useState(0)
  const [selected, setSelected] = React.useState<string[]>([])

  const toggleInterest = (label: string) => {
    setSelected((prev) =>
      prev.includes(label) ? prev.filter((i) => i !== label) : [...prev, label]
    )
  }

  return (
    <div
      data-slot="onboarding-flow"
      style={animStyle}
      data-portal="https://mzizi.dev/components/onboarding-flow"
      role="main"
      aria-label="Onboarding"
      className="flex min-h-screen items-center justify-center bg-background px-4"
    >
      <Card className="w-full max-w-lg">
        {/* Progress indicator */}
        <CardHeader>
          <div className="flex items-center justify-between gap-2">
            {steps.map((s, i) => (
              <div key={s} className="flex flex-1 flex-col items-center gap-2">
                <div
                  className={`flex size-8 items-center justify-center rounded-full text-xs font-medium transition-colors ${
                    i < step
                      ? "bg-status-success-container text-status-success-on-container"
                      : i === step
                        ? "bg-primary text-primary-foreground"
                        : "bg-muted text-muted-foreground"
                  }`}
                >
                  {i < step ? <Check className="size-4" /> : i + 1}
                </div>
                <span className="text-sm text-muted-foreground">{s}</span>
              </div>
            ))}
          </div>
          {/* Progress bar */}
          <div className="mt-3 flex h-1 gap-2 overflow-hidden rounded-full">
            {steps.map((_, i) => (
              <div
                key={i}
                className={`flex-1 rounded-full transition-colors ${
                  i <= step ? "bg-status-info" : "bg-muted"
                }`}
              />
            ))}
          </div>
        </CardHeader>

        <CardContent>
          {/* Step 1: Welcome */}
          {step === 0 && (
            <div className="space-y-4 text-center">
              <div className="mx-auto flex h-1 w-32 overflow-hidden rounded-full">
                <div className="flex-1 bg-status-info" />
                <div className="flex-1 bg-status-premium" />
                <div className="flex-1 bg-status-success" />
                <div className="flex-1 bg-status-warning" />
                <div className="flex-1 bg-status-danger" />
              </div>
              <CardTitle className="font-serif text-2xl">Welcome to Mukoko</CardTitle>
              <p className="text-sm text-muted-foreground">
                Your gateway to the African digital ecosystem. Let us set up your experience in a
                few quick steps.
              </p>
            </div>
          )}

          {/* Step 2: Profile setup */}
          {step === 1 && (
            <div className="space-y-4">
              <CardTitle className="font-serif text-lg">Set up your profile</CardTitle>
              <div className="flex items-center gap-4">
                <Avatar className="size-16">
                  <AvatarFallback>
                    <Upload className="size-5 text-muted-foreground" />
                  </AvatarFallback>
                </Avatar>
                <Button variant="outline" size="sm">
                  Upload photo
                </Button>
              </div>
              <div className="space-y-2">
                <Label htmlFor="onboard-name">Display name</Label>
                <Input id="onboard-name" placeholder="Your name" />
              </div>
              <div className="space-y-2">
                <Label htmlFor="onboard-bio">Bio</Label>
                <Input id="onboard-bio" placeholder="Tell us about yourself" />
              </div>
            </div>
          )}

          {/* Step 3: Interests */}
          {step === 2 && (
            <div className="space-y-4">
              <CardTitle className="font-serif text-lg">Pick your interests</CardTitle>
              <p className="text-sm text-muted-foreground">
                Choose topics you care about. This helps us personalize your feed.
              </p>
              <div className="flex flex-wrap gap-2">
                {interests.map((interest) => (
                  <button
                    key={interest.label}
                    onClick={() => toggleInterest(interest.label)}
                    className={`rounded-full border px-3 py-1.5 text-sm font-medium transition-all ${
                      selected.includes(interest.label)
                        ? interest.color
                        : "border-border text-muted-foreground hover:border-foreground/20 hover:text-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
                    }`}
                  >
                    {selected.includes(interest.label) && <Check className="mr-1 inline size-3" />}
                    {interest.label}
                  </button>
                ))}
              </div>
              {selected.length > 0 && (
                <div className="flex flex-wrap gap-2">
                  {selected.map((s) => (
                    <Badge key={s} variant="secondary">
                      {s}
                    </Badge>
                  ))}
                </div>
              )}
            </div>
          )}

          {/* Step 4: Complete */}
          {step === 3 && (
            <div className="space-y-4 text-center">
              <div className="mx-auto flex size-16 items-center justify-center rounded-full bg-status-warning/15">
                <Sparkles className="size-8 text-status-warning-text" />
              </div>
              <CardTitle className="font-serif text-2xl">You are all set!</CardTitle>
              <p className="text-sm text-muted-foreground">
                Welcome to the Mukoko ecosystem. Start exploring and connecting with your community.
              </p>
              <div className="mx-auto flex h-1 w-32 overflow-hidden rounded-full">
                <div className="flex-1 bg-status-info" />
                <div className="flex-1 bg-status-premium" />
                <div className="flex-1 bg-status-success" />
                <div className="flex-1 bg-status-warning" />
                <div className="flex-1 bg-status-danger" />
              </div>
            </div>
          )}
        </CardContent>

        <CardFooter className="justify-between gap-2">
          {step > 0 && step < 3 ? (
            <Button variant="ghost" size="sm" onClick={() => setStep((s) => s - 1)}>
              <ArrowLeft className="size-4" />
              Back
            </Button>
          ) : (
            <div />
          )}
          <div className="flex gap-2">
            {step < 3 && step > 0 && (
              <Button variant="ghost" size="sm" onClick={() => setStep((s) => s + 1)}>
                Skip
              </Button>
            )}
            {step < 3 ? (
              <Button size="sm" onClick={() => setStep((s) => s + 1)}>
                {step === 0 ? "Get started" : "Next"}
                <ArrowRight className="size-4" />
              </Button>
            ) : (
              <Button size="sm">Go to dashboard</Button>
            )}
          </div>
        </CardFooter>
      </Card>
    </div>
  )
}

export { OnboardingFlow }
