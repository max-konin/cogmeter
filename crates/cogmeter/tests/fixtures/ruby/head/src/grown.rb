# The head version: the method grew past the hotspot threshold.
def total(order)
  total = zero(order)

  order.lines.each do |line|
    if line.active
      case line.kind
      when :item
        if line.discounted
          total += discount(line)
        else
          total += price(line)
        end
      when :fee
        line.parts.each do |part|
          if part.taxed
            total += tax(part)
          else
            total += part.amount
          end
        end
      else
        while pending(line)
          total += settle(line)
        end
      end
    end
  end

  return total
end
